import {getContext,setContext,untrack} from 'svelte';
import {sidebarPortalListeners} from '../sidebar-portal.js';
// React's SimpleEventPlugin runs no onClick or onClickCapture for a secondary-button click (see control-dom.js).
import {disabledControl,secondaryClick} from './control-dom.js';

export function popupRef(initial) {
  // Svelte clears a binding with undefined, React clears a DOM ref with null.
  let value=initial;
  return {get current(){return value;},set current(next){value=next===undefined && initial===null?null:next;}};
}

export function popupDomRef() {
  let value=$state.raw(null);
  return {get current(){return value;},set current(node){value=node??null;}};
}

export function observeExternalAnchor(deps,apply) {
  $effect(()=>{
    const [open,portal,ref]=deps();
    if(!open||!portal||!ref) return untrack(apply);
    let previous=ref.current;
    let release=untrack(apply);
    const observer=new MutationObserver(()=>{
      if(ref.current===previous)return;
      previous=ref.current;
      release?.();
      release=untrack(apply);
    });
    observer.observe((previous?.ownerDocument??document).documentElement,{subtree:true,childList:true});
    return ()=>{observer.disconnect();release?.();};
  });
}

// React delivers DOM events from inside a createPortal subtree to the portal's owners in the component tree; in
// Svelte an event inside a node moved to <body> stops at <body>. A component whose React handlers relied on that
// (Modal onKeyDownCapture) provides a portal owner; every body portal created below it registers its node, and the
// owner listens there too. Owners register with their own owner, so nested dialogs reach outer ones as in React.
const portalOwner=Symbol('portal owner');

/**
 * Provide a portal owner to descendants. Call during component init, after the component's own createBodyPortal().
 * @param listen - (node) => cleanup: start listening on a portaled node owned by this component.
 * @returns register(node) => cleanup, which also registers the node with the enclosing owner.
 */
export function providePortalOwner(listen) {
  const parent=getContext(portalOwner);
  const register=node=>{
    // Outer owners listen first: React runs capture handlers from the outermost owner inward.
    const stops=[parent?.(node),listen(node)];
    return ()=>{for(const stop of stops) stop?.();};
  };
  setContext(portalOwner,register);
  return register;
}

/**
 * A capture listener for an owner's handler. Every owner of a portaled node listens on that same node, where a native
 * stopPropagation() does not stop the next listener; React's stops the inner owners' capture handlers. So a listener
 * skips the handler once an earlier one (an outer owner) has stopped the event.
 */
export function ownerCapture(handler) {
  return event=>{if(!event.cancelBubble && !secondaryClick(event)) handler(event);};
}


// React does not run these handlers on a disabled button, input, select or textarea (getListener); onMouseOver,
// onMouseOut, onContextMenu and the rest still run.
const disabledMouseEvents=new Set(['click','dblclick','mousedown','mousemove','mouseup']);
function skipsDisabled(node,type) {
  return disabledMouseEvents.has(type) && disabledControl(node);
}

/**
 * A bubble listener for an owner's handler on a portaled node (React onFocus/onBlur and the like on an element whose
 * React tree holds the portal). The owner must run after the portal's own handlers, which Svelte runs from its
 * document (or mount-root) listener, and not at all once one of them stopped the event: the handler is queued for the
 * document's bubble phase, and the owners queued for one event run inner first (owners register outer first).
 *
 * No microtask: a browser-driven dispatch (Tab moving focus) runs a microtask checkpoint after each listener, between
 * the portal and the document. The document runner removes itself when it runs. A dispatch stopped before the
 * document leaves its runner pending; a capture listener on that document, present only while one is pending, drops
 * it at the start of the next dispatch of that type there once that dispatch is over (eventPhase NONE) or when the
 * same event object is dispatched again, so a retained or reused event neither skips nor repeats its owners. A nested
 * dispatch of the same type keeps the outer one's runner; the same event dispatched in another document drops the
 * runner left in the first. release() (call it when the owner's portal goes away) drops the owner from runners whose
 * dispatch is over and removes the listeners once no owner is left in them; during the owner's own dispatch it drops
 * the runner if the event was already stopped below the document, and otherwise looks again after the dispatch.
 * Known difference: the owner runs at the document, after native listeners on <body>; one of them that stops the
 * event skips the owner, which React (listening at its root container, below <body>) has already run.
 */
export function ownerBubble(handler) {
  const listener=event=>{
    const document=event.currentTarget?.ownerDocument ?? globalThis.document;
    let pending=pendingBubbles.get(event);
    if(pending!==undefined && pending.document!==document) {settleBubble(event);pending=undefined;}
    if(pending===undefined) {
      const queue=[];
      const run=other=>{
        if(other!==event) return;
        settleBubble(event);
        for(const {handler:queued} of queue.reverse()) if(!event.cancelBubble) queued(event);
      };
      pending={document,type:event.type,queue,run};
      pendingBubbles.set(event,pending);
      document.addEventListener(event.type,run);
      watchDispatchStart(document,event.type);
    }
    pending.queue.push({listener,handler});
  };
  const drop=(event,pending)=>{
    const {queue}=pending;
    for(let index=queue.length-1;index>=0;index--) if(queue[index].listener===listener) queue.splice(index,1);
    if(queue.length===0) settleBubble(event);
  };
  listener.release=()=>{
    for(const [event,pending] of [...pendingBubbles]) {
      if(pending.queue.every(entry=>entry.listener!==listener)) continue;
      if(event.eventPhase===0) drop(event,pending);
      // Released while its event is still being dispatched (the portal torn down by a listener on the way): React
      // collected its listeners before dispatch, so the owner still runs if the event reaches the document. If it was
      // stopped below the document already, the runner can never run; otherwise look again once the dispatch is over.
      else if(event.cancelBubble && currentNode(event)!==pending.document) settleBubble(event);
      else setTimeout(()=>{if(pendingBubbles.get(event)===pending && event.eventPhase===0) drop(event,pending);});
    }
  };
  return listener;
}
const pendingBubbles=new Map();
// The node the dispatch is at, past Svelte's currentTarget override during its delegated walk.
const currentTargetOf=Object.getOwnPropertyDescriptor(Event.prototype,'currentTarget').get;
function currentNode(event) {return currentTargetOf.call(event);}
const dispatchWatchers=new Map();
function settleBubble(event) {
  const pending=pendingBubbles.get(event);
  if(pending===undefined) return;
  pendingBubbles.delete(event);
  const {document,type}=pending;
  document.removeEventListener(type,pending.run);
  for(const other of pendingBubbles.values()) if(other.document===document && other.type===type) return;
  const watchers=dispatchWatchers.get(document), watch=watchers?.get(type);
  if(watch===undefined) return;
  document.removeEventListener(type,watch,true);
  watchers.delete(type);
  if(watchers.size===0) dispatchWatchers.delete(document);
}
function watchDispatchStart(document,type) {
  let watchers=dispatchWatchers.get(document);
  if(watchers===undefined) dispatchWatchers.set(document,watchers=new Map());
  if(watchers.has(type)) return;
  const watch=event=>{
    for(const [other,pending] of [...pendingBubbles]) {
      if(pending.document===document && pending.type===type && (other===event || other.eventPhase===0)) settleBubble(other);
    }
  };
  document.addEventListener(type,watch,true);
  watchers.set(type,watch);
}

// Svelte keeps an element's delegated handlers (onclick and the like) under a private symbol (svelte 5
// dom/elements/events.js, Symbol('events')); there is no public way to run them for an element off the event path.
function delegatedHandlers(node) {
  for(const symbol of Object.getOwnPropertySymbols(node)) if(symbol.description==='events') return node[symbol];
}

/**
 * Deliver an event that bubbled out of a body portal to the portal's owners, as React delivers a portal event to the
 * portal's ancestors in the component tree: the delegated handlers of `home` (where the portal was rendered) and its
 * ancestors run in order, with currentTarget set to each, until one stops propagation. Call it from the portaled
 * root's own delegated handler, so the portal's inner handlers have run first. Owners that are themselves portaled
 * roots forward further from their own handler. Native listeners and capture handlers of owners are not run
 * (React does not run native listeners of logical ancestors either; onClickCapture owners are a known difference).
 */
export function forwardToOwners(event,home) {
  if(secondaryClick(event)) return;
  // The stop flag is read through Event.prototype: a checkbox's pending change report (control-dom.js
  // afterClickHandlers) hooks reads of event.cancelBubble as the end of Svelte's walk, which must wait for the owners.
  const stopped=stopFlag(event);
  if(home==null || stopped()) return;
  const document=home.ownerDocument, saved=Object.getOwnPropertyDescriptor(event,'currentTarget');
  try {
    for(let node=home;node!==null && node!==document.body && node!==document.documentElement && node!==document;node=node.parentNode) {
      const handler=delegatedHandlers(node)?.[event.type];
      if(handler==null || skipsDisabled(node,event.type)) continue;
      Object.defineProperty(event,'currentTarget',{configurable:true,get(){return node;}});
      // As React's dispatch: an owner that throws is reported and the owners above it still run.
      try {handler.call(node,event);} catch(error) {reportListenerError(error);}
      if(stopped()) break;
    }
  } finally {
    if(saved) Object.defineProperty(event,'currentTarget',saved); else delete event.currentTarget;
  }
}

// React's bubbling mouse and key events that Svelte delegates (onauxclick and the like are native listeners there, so
// they cannot be run for an owner off the event path). Pointer events are left out: the sidebar's pointer tracking
// already listens on every body portal below it (createBodyPortal), and enter/leave go through logicalPointerArea.
const forwardedEvents=['click','dblclick','contextmenu','mousedown','mouseup','mousemove','mouseover','mouseout','keydown','keyup'];

/**
 * Delegated handlers for a body portal's root that forward React's bubbling mouse and key events to the portal's
 * owners (forwardToOwners). Spread them on the portaled root: {...ownerForwarding(() => home)}.
 */
export function ownerForwarding(home) {
  const out={};
  for(const type of forwardedEvents) out['on'+type]=event=>forwardToOwners(event,home());
  return out;
}

/**
 * React's onPointerEnter/onPointerLeave follow the component tree: a body portal rendered below an element is inside
 * it, so moving between the element and such a portal is neither a leave nor an enter, and leaving the portal for
 * the page is a leave. member(node) => cleanup adds a node (the element, the component's own portal, and every
 * descendant portal registered through providePortalOwner) whose native pointerenter/pointerleave report enter and
 * leave when the related target is outside all members.
 */
export function logicalPointerArea(enter,leave) {
  const members=new Set();
  const inside=related=>{
    if(!(related instanceof Node)) return false;
    for(const node of members) if(node.contains(related)) return true;
    return false;
  };
  const onEnter=event=>{if(!inside(event.relatedTarget)) enter(event);};
  const onLeave=event=>{if(!inside(event.relatedTarget)) leave(event);};
  return {
    inside,
    member(node) {
      members.add(node);
      node.addEventListener('pointerenter',onEnter);
      node.addEventListener('pointerleave',onLeave);
      return ()=>{members.delete(node);node.removeEventListener('pointerenter',onEnter);node.removeEventListener('pointerleave',onLeave);};
    },
  };
}

function stopFlag(event) {
  for(let proto=Object.getPrototypeOf(event);proto!==null;proto=Object.getPrototypeOf(proto)) {
    const descriptor=Object.getOwnPropertyDescriptor(proto,'cancelBubble');
    if(descriptor) return ()=>descriptor.get.call(event);
  }
  return ()=>event.cancelBubble;
}

// React's reportGlobalError: the host's reportError, else an ErrorEvent on the window (console.error if not handled).
function reportListenerError(error) {
  if(typeof reportError==='function') {reportError(error);return;}
  const view=typeof window==='object'?window:undefined;
  if(view && typeof view.ErrorEvent==='function') {
    const message=typeof error==='object' && error!==null && typeof error.message==='string'?String(error.message):String(error);
    if(!view.dispatchEvent(new view.ErrorEvent('error',{bubbles:true,cancelable:true,message,error}))) return;
  }
  console.error(error);
}

/** The enclosing portal owner's register(node) => cleanup, or undefined. Call during component init. */
export function portalOwnerRegistration() {
  return getContext(portalOwner);
}

export function createBodyPortal() {
  const listen=sidebarPortalListeners();
  const owner=getContext(portalOwner);
  return node=>{
    node.ownerDocument.body.appendChild(node);
    const stop=listen(node);
    const release=owner?.(node);
    return {destroy(){release?.();stop?.();node.remove();}};
  };
}

