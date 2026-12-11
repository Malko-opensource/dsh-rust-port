// Shared fixtures of the liveshare parity tests (original React components vs app/src/experimental/liveshare).
import {translator} from './experimental-ui-kit.js';
import {en} from '../../../app/src/client-modules/packages/experimental/liveshare/src/client/locales.js';

export const ORIGINAL_CLIENT='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/';
export const t=translator(en);
export {en};

/** Pointer events the Tooltip anchors listen to (jsdom lacks PointerEvent). */
export const pointer=(selector,type)=>async({query,dispatch})=>{
  // React derives onPointerEnter/Leave from pointerover/out; Svelte listens to pointerenter/leave itself.
  const pair={pointerenter:'pointerover',pointerleave:'pointerout'}[type];
  dispatch(()=>{
    for(const [name,bubbles] of pair?[[pair,true],[type,false]]:[[type,true]]) {
      const event=new MouseEvent(name,{bubbles});
      Object.defineProperty(event,'pointerType',{value:'mouse'});
      query(selector).dispatchEvent(event);
    }
  });
};

/** Wait for queued promise callbacks (catalog reads, Remote calls) in either framework. */
export const settle=(rounds=5)=>async({dispatch,framework})=>{
  for(let i=0;i<rounds;i++){
    if(framework==='react') await dispatch(async()=>{await new Promise(r=>setTimeout(r));});
    else {await new Promise(r=>setTimeout(r));dispatch(()=>{});}
  }
};

/** Browser APIs jsdom lacks that the Tooltip primitives read on hover. */
export function stubHoverApis(vi) {
  vi.stubGlobal('matchMedia',query=>({matches:true,media:query,addEventListener(){},removeEventListener(){},addListener(){},removeListener(){}}));
  vi.stubGlobal('ResizeObserver',class{observe(){}unobserve(){}disconnect(){}});
}

/**
 * Drop whitespace-only text between elements (template formatting inside Svelte primitives, e.g. the
 * Tooltip bubble's trailing " "), so a comparison reads only rendered content.
 */
export function noBlankText(tree) {
  if(Array.isArray(tree)) return tree.map(noBlankText);
  if(!tree || typeof tree!=='object') return tree;
  if(tree.tag) return {...tree,children:tree.children.filter(c=>typeof c!=='string'||c.trim()!=='').map(noBlankText)};
  return Object.fromEntries(Object.entries(tree).map(([k,v])=>[k,noBlankText(v)]));
}

/**
 * Controlled-prop harness: `harness.reset(log)` (call inside a props factory) starts a fresh queue for the
 * framework being rendered; `harness.set(name, prop)` builds a callback that logs `[name, value]` and queues
 * `{[prop]: value}`; the `harness.flush` step feeds queued values back as props, like an owner's state would.
 */
export function controlled() {
  let queue=[],log=[];
  return {
    reset(next){queue=[];log=next;},
    set:(name,prop)=>value=>{log.push([name,value]);if(prop) queue.push({[prop]:value});},
    flush:async({update})=>{for(const next of queue.splice(0)) update(next);},
  };
}

/** First differing path between two normalized records (debug aid: set LIVESHARE_DIFF=1). */
export function firstDiff(a,b,path='') {
  if(a===b) return undefined;
  if(typeof a!=='object'||typeof b!=='object'||a===null||b===null) return {path,actual:a,expected:b};
  const keys=new Set([...Object.keys(a),...Object.keys(b)]);
  for(const key of keys){const found=firstDiff(a[key],b[key],path+'/'+key);if(found) return found;}
  return undefined;
}
export function report(actual,expected){
  if(process.env.LIVESHARE_DIFF){const d=firstDiff(actual,expected);if(d) console.log(JSON.stringify(d,null,1).slice(0,3000));}
}

/**
 * React mirrors a controlled input's value into the `value` attribute; Svelte sets only the property. Drop the
 * attribute from both trees — the live values are compared through `inputValues` steps instead.
 */
export function noValueAttribute(tree) {
  if(Array.isArray(tree)) return tree.map(noValueAttribute);
  if(!tree || typeof tree!=='object') return tree;
  if(tree.tag) {
    const {value:_value,...attributes}=tree.attributes;
    return {...tree,attributes:tree.tag==='input'?attributes:tree.attributes,children:tree.children.map(noValueAttribute)};
  }
  return Object.fromEntries(Object.entries(tree).map(([k,v])=>[k,noValueAttribute(v)]));
}
/** Step that logs every input's live value and checked state. */
export const inputValues=async({queryAll,log})=>{log.push(['inputs',queryAll('input').map(i=>i.type==='checkbox'?i.checked:i.value)]);};
