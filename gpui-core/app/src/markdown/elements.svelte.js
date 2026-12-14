import {tick} from 'svelte';
import {createSubscriber} from 'svelte/reactivity';
import {nativeControlProps} from '../primitives/control-dom.js';

export const Fragment = Symbol('Markdown fragment');
export const shikiOutput = Symbol('Shiki output');
export const widgetNames = Object.freeze(Object.fromEntries(
  ['StateDot','JsonBlock','DisclosureRow','IconBrowseOutlineRegular','IconContextInjectionOutlineRegular','ReferenceIconRegular','Tooltip','HoverCard','DraggableImage','ImagePreview','ImageLightbox','FoldToggle','IconCheckOutlineRegular',
    'IconCopyOutlineRegular','IconNowrapFillRegular','IconWrapFillRegular'].map(name=>[name,Symbol(name)])
));
const controls=new WeakMap();
export function svelteControl(component){
  const tag=Object.freeze({});
  controls.set(tag,component);
  return tag;
}
export const readControl=type=>controls.get(type);
export const mounted = (initialize,subscriptions=false) => ({initialize,subscriptions});
export const highlightedCode = html => ({type:shikiOutput,html});
export function element(type, attributes, ...children) {
  const {key, ...props} = attributes ?? {};
  if(children.length) props.children=children.length===1?children[0]:children;
  return {type,key,props};
}
export const createElement=element;

export function stateCell(initial) {
  let value=$state.raw(typeof initial==='function'?initial():initial);
  const set=next=>{value=typeof next==='function'?next(value):next;};
  return {read:()=>[value,set]};
}
export function memoCell() {
  let previous,value;
  return (deps,compute)=>{
    if(!previous || previous.length!==deps.length || deps.some((dep,i)=>!Object.is(dep,previous[i]))) {
      value=compute();
      previous=deps;
    }
    return value;
  };
}
// Svelte attaches the reference on commit. Start observation after that commit.
// Once visible, an instance retains activation across languages and text updates.
export function observeOnce(supported,observe) {
  let active=false,target;
  const depend=createSubscriber(update=>{
    let live=true,stop;
    tick().then(()=>{
      if(live && target?.current) stop=observe(target.current,()=>{active=true;update();});
    });
    return ()=>{live=false;stop?.();};
  });
  return (ref,lang)=>{
    if(!supported(lang)) return false;
    target=ref;
    if(!active) depend();
    return active;
  };
}

const svgNames={strokeWidth:'stroke-width',strokeLinecap:'stroke-linecap',strokeLinejoin:'stroke-linejoin',
  fillRule:'fill-rule',clipRule:'clip-rule',vectorEffect:'vector-effect',strokeMiterlimit:'stroke-miterlimit',
  strokeOpacity:'stroke-opacity',fillOpacity:'fill-opacity',clipPath:'clip-path',strokeDasharray:'stroke-dasharray'};
export const svgNamespace='http://www.w3.org/2000/svg';
export const mathNamespace='http://www.w3.org/1998/Math/MathML';
export function attributes(props,ns) {
  const attrs=nativeControlProps(props);
  if(ns===svgNamespace) for(const [from,to] of Object.entries(svgNames)) {
    if(Object.hasOwn(attrs,from)) {attrs[to]=attrs[from];delete attrs[from];}
  }
  for(const [name,value] of Object.entries(attrs)) if(name.startsWith('data-') && typeof value==='boolean') attrs[name]=String(value);
  return attrs;
}
export const voidTags=new Set(['area','base','br','col','embed','hr','img','input','link','meta','param','source','track','wbr']);



// Occurrences with the same explicit key still have separate render slots.
export function keyedChildren(children) {
  const counts=new Map();
  return children.map((child,index)=>{
    if(child?.key===undefined)return {child,key:'index:'+index};
    const key=String(child.key),occurrence=counts.get(key)??0;
    counts.set(key,occurrence+1);
    return {child,key:JSON.stringify([key,occurrence])};
  });
}
