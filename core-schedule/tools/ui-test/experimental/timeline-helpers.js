// Shared fixtures of the timeline parity tests (original React components vs app/src/experimental/timeline).
import {translator} from './experimental-ui-kit.js';
import {en} from '../../../app/src/client-modules/packages/experimental/timeline/src/client/locales.js';
export {pointer,settle,stubHoverApis} from './liveshare-helpers.js';

export const t=translator(en);
export {en};

/** A stored task record with the fields the client views read. */
export function task(id,patch={}) {
  return {id,parent:null,title:`Task ${id}`,status:'pending',mode:'serial',done:[0,1],remaining:null,timeShare:1,
    priority:'normal',description:'',note:'',details:'',history:[],...patch};
}

/** Open or close a <details>; jsdom queues the native toggle event as a task. */
export const toggleDetails=(selector,open)=>async({query,dispatch,framework})=>{
  const node=query(selector);if(!node) return;
  node.open=open;
  if(framework==='react') await dispatch(async()=>{await new Promise(r=>setTimeout(r,5));});
  else {await new Promise(r=>setTimeout(r,5));dispatch(()=>{});}
};

/**
 * Only the Menu primitive's CSS anchor names (`--dsh-menu-[trigger-]<generated id>` in style attributes, built from
 * React useId / Svelte ids) are compared by first-seen order, like the kit's stableIds does for id attributes.
 * Text, whitespace and input values are compared as rendered.
 */
export function comparable(tree) {
  const seen=new Map();
  const name=value=>value.replace(/--dsh-menu-(trigger-)?([^;\s,)]+)/g,(_m,trigger,id)=>{
    if(!seen.has(id)) seen.set(id,'id'+seen.size);
    return `--dsh-menu-${trigger??''}${seen.get(id)}`;
  });
  const walk=node=>{
    if(Array.isArray(node)) return node.map(walk);
    if(!node || typeof node!=='object') return node;
    if(node.tag) return {...node,attributes:Object.fromEntries(Object.entries(node.attributes).map(([k,v])=>[k,k==='style'?name(v):v])),
      children:walk(node.children)};
    return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
  };
  return walk(tree);
}
