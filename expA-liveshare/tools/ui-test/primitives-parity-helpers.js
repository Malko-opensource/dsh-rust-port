// Shared helpers for the primitives parity case files.
import {ORIGINAL_ROOT} from '../sibling-repos.mjs';
export const ORIGINAL_CLIENT=ORIGINAL_ROOT+'/packages/client/ui-primitives/src/client/';
/** Element descriptor: a React element for the original, a raw snippet (single root) for the port. */
export function el(tag,attributes={},...children) { return {el:tag,attributes,children}; }
export const click=selector=>async({query,dispatch})=>{dispatch(()=>query(selector).click());};
export const key=(selector,keyName,init={})=>async({query,dispatch})=>{
  dispatch(()=>query(selector).dispatchEvent(new KeyboardEvent('keydown',{key:keyName,bubbles:true,cancelable:true,...init})));
};
export const port=name=>()=>import(`../../app/src/primitives/${name}.svelte`);
/**
 * Pointer enter/leave as a browser sends them: pointerover/pointerout (React synthesizes enter/leave from these)
 * and the non-bubbling pointerenter/pointerleave (Svelte listens to these). pointerType 'pen' skips the
 * any-hover media query, which jsdom lacks.
 */
export const pointer=(selector,kind)=>async({query,dispatch})=>{
  const target=query(selector);
  const make=(type,bubbles)=>{const event=new MouseEvent(type,{bubbles,cancelable:true,relatedTarget:null});Object.defineProperty(event,'pointerType',{value:'pen'});return event;};
  const path=[];
  for(let node=target;node!==null && node!==node.ownerDocument.body;node=node.parentElement) path.push(node);
  dispatch(()=>{
    if(kind==='enter'){target.dispatchEvent(make('pointerover',true));for(const node of path.reverse()) node.dispatchEvent(make('pointerenter',false));}
    else{target.dispatchEvent(make('pointerout',true));for(const node of path) node.dispatchEvent(make('pointerleave',false));}
  });
};
/** Run several steps as one: the harness snapshots only after the last, so no snapshot falls on a pending timer
 *  or load whose completion time differs between the frameworks. */
export const seq=(...steps)=>async step=>{for(const part of steps) await part(step);};
/** Let timers run; React flushes inside act. */
export const wait=ms=>async({framework,dispatch})=>{
  const sleep=()=>new Promise(resolve=>setTimeout(resolve,ms));
  if(framework==='react'){const {act}=globalThis.__parityReact;await act(sleep);} else {await sleep();dispatch(()=>{});}
};
/** Edit a text control as a user would: set its value through the native setter (React's value tracker sees the
 *  change) and dispatch the bubbling input event; the step records the control's value property after the handlers. */
export const typeText=(selector,text)=>async({query,dispatch,log})=>{
  const control=query(selector);
  const proto=control instanceof HTMLTextAreaElement?HTMLTextAreaElement.prototype:HTMLInputElement.prototype;
  dispatch(()=>{Object.getOwnPropertyDescriptor(proto,'value').set.call(control,text);control.dispatchEvent(new Event('input',{bubbles:true}));});
  await Promise.resolve();
  log.push('value:'+control.value);
};
/**
 * A controllable IntersectionObserver for cases with viewport: true (installed by the harness for each framework run):
 * nothing intersects until a step calls intersect, so code blocks first render their plain fallback; intersect then
 * reports every observed element as visible, which starts highlighting in both frameworks.
 */
export const viewport={observers:new Set(),install(){
  const observers=this.observers;
  observers.clear();
  globalThis.IntersectionObserver=class {
    constructor(callback){this.callback=callback;this.targets=new Set();observers.add(this);}
    observe(target){this.targets.add(target);}
    unobserve(target){this.targets.delete(target);}
    disconnect(){this.targets.clear();observers.delete(this);}
    takeRecords(){return [];}
  };
},remove(){delete globalThis.IntersectionObserver;this.observers.clear();}};
export const intersect=async({dispatch})=>{
  for(const observer of [...viewport.observers]) {
    const entries=[...observer.targets].map(target=>({target,isIntersecting:true,intersectionRatio:1}));
    if(entries.length>0) dispatch(()=>observer.callback(entries,observer));
  }
};
/** Fail the step unless the selector matches inside the rendered target; logs the selector. */
export const expectPresent=selector=>async({target,log})=>{
  if(target.querySelector(selector)===null) throw Error('missing '+selector+': '+target.innerHTML.slice(0,600));
  log.push('present:'+selector);
};
/** Wait (up to ms) until the selector matches inside the rendered target, letting timers and loads run. */
export const waitFor=(selector,ms=10000)=>async step=>{
  const deadline=Date.now()+ms;
  while(step.target.querySelector(selector)===null) {
    if(Date.now()>deadline) throw Error(step.framework+' timed out waiting for '+selector+': '+step.target.innerHTML.slice(-700)+' observers:'+[...viewport.observers].map(o=>o.targets.size));
    await wait(20)(step);
  }
  step.log.push('present:'+selector);
};
