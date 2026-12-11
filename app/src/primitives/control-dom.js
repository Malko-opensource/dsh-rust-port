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
    out[name]=name==='style'?nativeStyle(props[key]):props[key];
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
