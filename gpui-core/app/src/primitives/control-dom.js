import {flushSync, untrack} from 'svelte';

const unitlessStyles=new Set((
  'animationIterationCount aspectRatio borderImageOutset borderImageSlice borderImageWidth boxFlex boxFlexGroup boxOrdinalGroup '+
  'columnCount columns flex flexGrow flexPositive flexShrink flexNegative flexOrder gridArea gridRow gridRowEnd gridRowSpan gridRowStart '+
  'gridColumn gridColumnEnd gridColumnSpan gridColumnStart fontWeight lineClamp lineHeight opacity order orphans scale tabSize widows zIndex zoom '+
  'fillOpacity floodOpacity stopOpacity strokeDasharray strokeDashoffset strokeMiterlimit strokeOpacity strokeWidth '+
  'MozAnimationIterationCount MozBoxFlex MozBoxFlexGroup MozLineClamp msAnimationIterationCount msFlex msZoom msFlexGrow msFlexNegative '+
  'msFlexOrder msFlexPositive msFlexShrink msGridColumn msGridColumnSpan msGridRow msGridRowSpan WebkitAnimationIterationCount '+
  'WebkitBoxFlex WebKitBoxFlexGroup WebkitBoxOrdinalGroup WebkitColumnCount WebkitColumns WebkitFlex WebkitFlexGrow WebkitFlexPositive '+
  'WebkitFlexShrink WebkitLineClamp'
).split(' '));

function nativeStyle(styles) {
  if(!styles || typeof styles!=='object') return styles;
  const style=typeof document==='undefined'?undefined:document.createElement('div').style;
  const server=[];
  for(const [key,value] of Object.entries(styles)) {
    if(value==null || typeof value==='boolean' || value==='') continue;
    const custom=key.startsWith('--');
    const text=!custom&&typeof value==='number'&&value!==0&&!unitlessStyles.has(key)?value+'px':String(value).trim();
    if(!style){
      const name=custom?key:key.replace(/[A-Z]/g,c=>'-'+c.toLowerCase()).replace(/^ms-/,'-ms-');
      server.push(name+':'+text);
    }else if(custom)style.setProperty(key,String(value));
    else style[key==='float'?'cssFloat':key]=text;
  }
  return style?style.cssText:server.length?server.join(';'):undefined;
}

// React's setValueForStyle for a style object key: null, a boolean or '' clears the property; a custom property goes
// through setProperty; any other key is assigned to the declaration as named (a value with a priority suffix, or a
// name that is no property such as 'margin-Left', sets nothing, as in React); a non-zero number on a length property
// gains 'px'.
export function setStyleValue(style,key,value) {
  const empty=value==null || typeof value==='boolean' || value==='';
  if(key.startsWith('--')) { style.setProperty(key,empty?'':String(value)); return; }
  const name=key==='float'?'cssFloat':key;
  const text=empty?'':typeof value==='number'&&value!==0&&!unitlessStyles.has(key)?value+'px':String(value).trim();
  style[name]=text;
}

// React runs no onClick or onClickCapture for a click with the secondary button, which some browsers and synthetic
// dispatches send (SimpleEventPlugin); the click still reaches native listeners, and a checkbox's change detection
// (ChangeEventPlugin) still runs. The port applies the check where a React click handler is translated or invoked:
// primaryClick wraps one (nativeControlProps does it for onClick/onClickCapture props, primitives for their own
// actions), and logical-owner forwarding checks it. Known difference: a consumer's own Svelte onclick or
// onclickcapture outside these paths still runs for a secondary-button click.
export function secondaryClick(event) {
  return event.type==='click' && event.button===2;
}
// React also withholds onClick, onDoubleClick, onMouseDown, onMouseMove, onMouseUp (and their capture forms) and
// onMouseEnter of a disabled button, input, select or textarea (react-dom getListener, by its disabled prop), even
// when the control is the event's target; Svelte runs a disabled element's delegated handler when it is the target,
// and its capture and mouseenter listeners always. Browsers dispatch mouse events other than click to disabled
// controls, and a script may dispatch any of them. Known difference: Svelte skips every delegated handler of a
// disabled ancestor of the target (a pointerdown on a disabled button's icon), which React runs. Known difference:
// the disabled state is read from the element, not React's committed disabled prop; they differ when a script sets
// `disabled` on the element directly.
const disableable=new Set(['BUTTON','INPUT','SELECT','TEXTAREA']);
export function disabledControl(node) {
  return node!=null && node.disabled===true && disableable.has(node.nodeName);
}
export function primaryClick(handler) {
  if(typeof handler!=='function') return handler;
  return function(event) { if(!secondaryClick(event) && !disabledControl(event.currentTarget)) return handler.call(this,event); };
}
export function enabledMouse(handler) {
  if(typeof handler!=='function') return handler;
  return function(event) { if(!disabledControl(event.currentTarget)) return handler.call(this,event); };
}
const disabledMouseProps=new Set(['onDoubleClick','onDoubleClickCapture','onMouseDown','onMouseDownCapture','onMouseMove',
  'onMouseMoveCapture','onMouseUp','onMouseUpCapture','onMouseEnter']);

// Property spreads also come from already ported Svelte consumers (for
// example a tooltip trigger). Keep their listeners and attachment symbols.
export function nativeControlProps(props) {
  const out=Object.create(null);
  for(const key of Reflect.ownKeys(props)) {
    if(!Object.prototype.propertyIsEnumerable.call(props,key)) continue;
    let name=key;
    if(typeof key==='string') {
      if(key==='children' || key==='key' || key==='ref') continue;
      if(key==='className') name='class';
      else if(key==='onDoubleClick' || key==='onDoubleClickCapture') name=key.endsWith('Capture')?'ondblclickcapture':'ondblclick';
      else if(/^on[A-Z]/.test(key)) name=key.toLowerCase();
      else if(key==='tabIndex') name='tabindex';
    }
    const value=props[key];
    out[name]=name==='style'?nativeStyle(value):key==='onClick' || key==='onClickCapture'?primaryClick(value)
      :disabledMouseProps.has(key)?enabledMouse(value):value;
  }
  return out;
}

export function controlRef(ref) {
  if(ref==null) return;
  return element=>untrack(()=>{
    if(typeof ref==='function'){
      const cleanup=ref(element);
      return typeof cleanup==='function'?cleanup:()=>ref(null);
    }
    ref.current=element;
    return ()=>{ ref.current=null; };
  });
}

// The existing tooltip uses a Svelte action returning {destroy}. An attachment
// is used here so exchanging the trigger action detaches the previous owner.
export function controlAction(action) {
  if(action==null) return;
  return element=>untrack(()=>{
    const result=action(element);
    return ()=>result?.destroy?.();
  });
}

// Native form.reset() uses the mount-time value of a controlled checkbox.
export function initialCheckboxDefault(element, checked) {
  element.defaultChecked=checked;
}

/**
 * React's value tracker for a checkbox/radio: the checked state last written through the property (by Svelte, an
 * owner's restore, the component) or last reported. React reports a checkbox change on click (ChangeEventPlugin),
 * and only when the control differs from the tracker; a click whose default a handler prevented still reports.
 * @returns {{changed(): boolean, release(): void}} changed() compares and updates the tracker.
 */
export function checkedTracker(input) {
  const property=Object.getOwnPropertyDescriptor(input.ownerDocument.defaultView.HTMLInputElement.prototype,'checked');
  let tracked=property.get.call(input);
  Object.defineProperty(input,'checked',{configurable:true,enumerable:true,
    get(){return property.get.call(this);},
    set(value){tracked=Boolean(value);property.set.call(this,value);}});
  return {
    changed(){const now=property.get.call(input);if(now===tracked) return false;tracked=now;return true;},
    release(){delete input.checked;},
  };
}

// React's value tracker for a text-like input: the value it last saw, including every value set through the element's
// own value property (as React's tracker records its own writes); a change is a value read that differs from it.
export function valueTracker(input) {
  const property=Object.getOwnPropertyDescriptor(input.ownerDocument.defaultView.HTMLInputElement.prototype,'value');
  let tracked=property.get.call(input);
  Object.defineProperty(input,'value',{configurable:true,enumerable:true,
    get(){return property.get.call(this);},
    set(value){tracked=''+value;property.set.call(this,value);}});
  return {
    changed(){const now=property.get.call(input);if(now===tracked) return false;tracked=now;return true;},
    release(){delete input.value;},
  };
}

// The click reports a checkbox owes React-style: React's root listener runs every onClick on the path, then onChange,
// then restores controlled inputs, all inside the native click dispatch.
const pendingClickReports=new WeakMap();
function inherited(object,key) {
  for(let proto=Object.getPrototypeOf(object);proto!==null;proto=Object.getPrototypeOf(proto)) {
    const descriptor=Object.getOwnPropertyDescriptor(proto,key);
    if(descriptor) return descriptor;
  }
}

/**
 * Run report after the click handlers on the path, still inside the click dispatch, as React runs onChange after
 * every onClick. Call from a delegated Svelte handler. Svelte's delegation walks the handlers from the target up to
 * the mount root inside one native listener, exposing the element it is at as event.currentTarget and reading
 * event.cancelBubble after each one (svelte 5 handle_event_propagation). The report runs at the read after the last
 * handler: the one below the mount root, or the one that stopped propagation. A native (non-Svelte) listener that
 * stops the click runs it from stopPropagation(); outside a delegated walk it runs at once.
 * Known differences: native listeners above the Svelte mount root run before the report (React: after), and a
 * native listener on the path that reads event.cancelBubble during the walk can see the report run at that read,
 * ahead of click handlers still to come (Checkbox's onChange before an outer onClick).
 */
export function afterClickHandlers(event,report) {
  const queued=pendingClickReports.get(event);
  if(queued) {queued.push(report);return;}
  const cancelBubble=inherited(event,'cancelBubble'), currentTarget=inherited(event,'currentTarget').get;
  const walkAt=()=>{const at=event.currentTarget;return at!==currentTarget.call(event)?at:null;};
  const reports=[report];
  // Safety net for a walk that never reaches either read: the window, still inside the dispatch.
  const view=event.composedPath().find(node=>node!=null && node.window===node);
  const onWindow=other=>{if(other===event) flush();};
  const restore=()=>{
    pendingClickReports.delete(event);
    view?.removeEventListener('click',onWindow);
    delete event.cancelBubble;delete event.stopPropagation;delete event.stopImmediatePropagation;
  };
  const flush=()=>{
    if(pendingClickReports.get(event)!==reports) return;
    restore();
    for(const pending of reports) pending();
  };
  if(walkAt()===null) {report();return;}
  pendingClickReports.set(event,reports);
  view?.addEventListener('click',onWindow);
  Object.defineProperty(event,'cancelBubble',{configurable:true,
    get(){
      const stopped=cancelBubble.get.call(event), at=walkAt();
      if(at!==null) {
        const path=event.composedPath();
        if(stopped || path[path.indexOf(at)+1]===currentTarget.call(event)) flush();
      }
      return stopped;
    },
    set(value){cancelBubble.set.call(event,value);}});
  for(const name of ['stopPropagation','stopImmediatePropagation']) {
    const method=inherited(event,name).value;
    Object.defineProperty(event,name,{configurable:true,value(){method.call(event);if(walkAt()===null) flush();}});
  }
}

export function controlAutofocus(element, initiallyRequested) {
  if(initiallyRequested) element.focus();
}

// React restores an owner-controlled input after the change callback. Read
// the owner's latest prop after synchronous updates, including a refused edit.
export function controlledEdit(event, request, read, property) {
  const input=event.currentTarget;
  try {request(event);} finally {
    flushSync();
    const value=read();
    if(input[property]!==value) input[property]=value;
  }
}

/**
 * The event a React onChange handler receives, over a native input/change event: the same event with type
 * 'change' (React's synthetic change event). Methods run on the native event; instanceof checks still hold.
 */
export function reactChangeEvent(event) {
  // currentTarget is the control, as on React's event, even when the handler runs after dispatch (checkbox clicks).
  const currentTarget=event.currentTarget;
  return new Proxy(event,{get(target,key){
    if(key==='type') return 'change';
    if(key==='currentTarget') return currentTarget;
    const value=Reflect.get(target,key,target);
    return typeof value==='function'?value.bind(target):value;
  }});
}
