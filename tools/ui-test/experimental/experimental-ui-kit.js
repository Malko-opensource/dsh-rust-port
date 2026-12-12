// Parity kit for the experimental client UI ports of liveshare, timeline, session-inspector, inspector, voice-input,
// read-aloud, cot-translation, stats, cua, sidechat, claude-code-mods, deepseek-chat-import and webworker-runtime.
// Renders the ORIGINAL React component (runnable original install, its package's own React copy) and the Svelte port
// with the same props and compares normalized DOM (tags, attributes, text, ARIA, CSS-module local names), including
// nodes portaled to document.body, after the initial render and after each scripted step.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import {flushSync} from 'svelte';
import {mountComponent} from '../mount.svelte.js';
import {bindSnapshotSelector} from '../../../app/src/sidebar-snapshot.js';

export const ORIGINAL=ORIGINAL_ROOT+'/';
export const experimentalPackage=name=>ORIGINAL+'packages/experimental/'+name+'/';

let loaded;
/** The original's React and react-dom/client (one real copy for every original package). */
export async function loadReact() {
  if(loaded) return loaded;
  const base=ORIGINAL+'packages/client/ui-primitives/node_modules/';
  const React=(await import(/* @vite-ignore */base+'react/index.js')).default;
  const {createRoot}=await import(/* @vite-ignore */base+'react-dom/client.js');
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  return loaded={React,createRoot,act:React.act};
}

// CSS module classes differ only by the file-path hash: `_<local>_<hash>` -> `<local>`.
const moduleClass=/^_(.+)_[0-9a-z]{5,6}$/;
export function normalClass(value) {
  return value.split(/\s+/).filter(Boolean).map(token=>token.replace(moduleClass,'$1')).join(' ');
}
function normalStyle(value) {
  return value.split(';').map(part=>part.trim()).filter(Boolean).map(part=>{
    const index=part.indexOf(':');
    return part.slice(0,index).trim()+': '+part.slice(index+1).trim();
  }).sort().join('; ');
}
const idAttributes=['id','for','aria-labelledby','aria-describedby','aria-controls','aria-owns','aria-activedescendant'];
export function normalize(node) {
  if(node.nodeType===3) return node.data;
  if(node.nodeType!==1) return null;
  const attributes={};
  for(const {name,value} of [...node.attributes].sort((a,b)=>a.name<b.name?-1:1)) {
    if(name.startsWith('data-svelte')) continue;
    attributes[name]=name==='class'?normalClass(value):name==='style'?normalStyle(value):value;
  }
  const children=[];
  for(const child of node.childNodes) {
    const value=normalize(child);
    if(value===null || value==='') continue;
    if(typeof value==='string' && typeof children.at(-1)==='string') children[children.length-1]+=value;
    else children.push(value);
  }
  return {tag:node.tagName.toLowerCase(),attributes,children};
}
// Generated ids (React useId `«r0»` / `_r_0_` / `:r0:`, Svelte $props.id() `c0`) differ by design. Only the generated
// substring of an id-referencing attribute is renamed, by first-seen order; literal ids and suffixes such as
// `-provider` stay as rendered, so a renamed control or a broken external selector still fails the comparison.
const generatedId=/«r[0-9a-z]+»|_r_[0-9a-z]+_|:r[0-9a-z]+:|\bc\d+\b/g;
export function stableIds(tree) {
  const seen=new Map();
  const id=value=>value.replace(generatedId,token=>{
    if(!seen.has(token)) seen.set(token,'<id'+seen.size+'>');
    return seen.get(token);
  });
  const walk=node=>{
    if(typeof node==='string' || !node) return node;
    if(Array.isArray(node)) return node.map(walk);
    if(node.tag) return {...node,attributes:Object.fromEntries(Object.entries(node.attributes).map(([k,v])=>
      [k,idAttributes.includes(k)?id(v):v])),children:node.children.map(walk)};
    return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
  };
  return walk(tree);
}
export function snapshot(target) {
  const extras=[...document.body.children].filter(node=>node!==target);
  return stableIds({root:[...target.childNodes].map(normalize).filter(v=>v!==null && v!==''),portals:extras.map(normalize)});
}

/**
 * Render one framework's component and replay steps.
 * @param framework 'react' | 'svelte'
 * @param component original React component or Svelte port
 * @param props (framework, log, React) => props
 * @param steps [[label, async ({target, dispatch, update, query, queryAll, log, framework}) => void]]
 * @param options {context: () => Map (Svelte), wrap: (React, element) => element}
 */
export async function run(framework,component,props,steps=[],options={}) {
  const target=document.createElement('div');
  document.body.append(target);
  const log=[];
  const record=[];
  let update,destroy;
  const env=await loadReact();
  const {React,createRoot,act}=env;
  const settle=async()=>{
    if(framework==='react') await act(async()=>{await Promise.resolve();await Promise.resolve();});
    else for(let i=0;i<3;i++){await Promise.resolve();flushSync();}
  };
  if(framework==='react') {
    const root=createRoot(target);
    let current=props(framework,log,React);
    update=next=>{
      current={...current,...next};
      const element=React.createElement(component,current);
      act(()=>root.render(options.wrap?options.wrap(React,element):element));
    };
    destroy=()=>act(()=>root.unmount());
    update({});
  } else {
    const instance=mountComponent(component,target,props(framework,log,React),options.context?.());
    update=next=>instance.update(next);
    destroy=()=>instance.destroy();
  }
  await settle();
  record.push({step:'render',...snapshot(target),log:[...log]});
  const dispatch=fn=>framework==='react'?act(fn):flushSync(fn);
  for(const [label,step] of steps) {
    await step({target,dispatch,update,query:selector=>document.body.querySelector(selector),
      queryAll:selector=>[...document.body.querySelectorAll(selector)],log,framework,React});
    await settle();
    record.push({step:label,...snapshot(target),log:[...log]});
  }
  if(framework==='react') destroy(); else await destroy();
  target.remove();
  document.body.replaceChildren();
  return record;
}

/** Run both frameworks; returns [expected, actual]. */
export async function both(original,port,props,steps,options={}) {
  const expected=await run('react',original,props,steps,options.react);
  const actual=await run('svelte',port,props,steps,options.svelte);
  if(process.env.PARITY_DEBUG) console.log(JSON.stringify({expected,actual},null,1));
  return [expected,actual];
}

/** A snapshot source both frameworks can read: `{getSnapshot, subscribe, set}`. */
export function store(initial) {
  let value=initial;const listeners=new Set();
  return {getSnapshot:()=>value,subscribe(l){listeners.add(l);return()=>listeners.delete(l);},
    set(next){value=typeof next==='function'?next(value):next;for(const l of [...listeners])l();}};
}
/** A `useX(selector)` hook prop over an observable source for either framework. */
export function observe(source,framework,React) {
  if(framework==='react') return (select=v=>v)=>select(React.useSyncExternalStore(source.subscribe,source.getSnapshot));
  const bound=bindSnapshotSelector(source);
  return (select=v=>v,equal)=>bound(select,equal);
}
/** A `useX(selector)` hook prop over a fixed value. */
export const fixed=value=>(select=v=>v)=>select(value);
/** Interpolating translator over a dictionary (same text on both sides). */
export const translator=dict=>(key,args={})=>{
  const text=dict[key];
  if(text===undefined) return key;
  return String(text).replace(/\{(\w+)\}/g,(token,name)=>name in args?String(args[name]):token);
};

export const click=selector=>async({query,dispatch})=>{dispatch(()=>query(selector).click());};
export const keydown=(selector,key,init={})=>async({query,dispatch})=>{
  dispatch(()=>query(selector).dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true,cancelable:true,...init})));
};
/** Set an input's value and fire input+change (React's onChange listens to `input`). */
export const typeInto=(selector,value)=>async({query,dispatch})=>{
  dispatch(()=>{
    const input=query(selector);
    const setter=Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input),'value').set;
    setter.call(input,value);
    input.dispatchEvent(new Event('input',{bubbles:true}));
    input.dispatchEvent(new Event('change',{bubbles:true}));
  });
};
