// Shared parity harness for the experimental client UI ports: renders the ORIGINAL React component (from the runnable
// original install, with its own React copy) and the Svelte port with the same props, then compares normalized DOM
// (tag tree, attributes, text, ARIA, CSS module local names), including nodes portaled to document.body, after the
// initial render and after each scripted step.
import {flushSync} from 'svelte';
import {mountComponent} from '../mount.svelte.js';
import {bindSnapshotSelector} from '../../../app/src/sidebar-snapshot.js';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/client/index.ts';
export {createSnapshotStore};

// jsdom has no ResizeObserver; both frameworks' popups observe their size.
if(typeof globalThis.ResizeObserver==='undefined') globalThis.ResizeObserver=class{observe(){}unobserve(){}disconnect(){}};
export const ORIGINAL='/Volumes/Backup/dsh-rust-port-checks/original-841f76d';
const REACT_HOME=ORIGINAL+'/packages/client/ui-primitives/node_modules/';
let loaded;
export async function react() {
  if(loaded) return loaded;
  const React=(await import(/* @vite-ignore */REACT_HOME+'react/index.js')).default;
  const {createRoot}=await import(/* @vite-ignore */REACT_HOME+'react-dom/client.js');
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  return loaded={React,createRoot,act:React.act};
}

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
export function normalize(node) {
  if(node.nodeType===3) return node.data;
  if(node.nodeType!==1) return null;
  const attributes={};
  for(const {name,value} of [...node.attributes].sort((a,b)=>a.name<b.name?-1:1)) {
    attributes[name]=name==='class'?normalClass(value):name==='style'?normalStyle(value):value;
  }
  const children=[];
  for(const child of node.childNodes) {
    const value=normalize(child);
    if(value===null || value==='') continue;
    if(typeof value==='string' && typeof children.at(-1)==='string') children[children.length-1]+=value;
    else children.push(value);
  }
  return {tag:node.tagName.toLowerCase(),attributes,children:trimEdges(children)};
}
// Ids minted by React useId and by Svelte $props.id() differ by design; compare id-valued attributes by first-seen order.
const ID_ATTRIBUTES=['id','for','aria-labelledby','aria-describedby','aria-controls','aria-owns','aria-activedescendant'];
export function stableIds(tree) {
  const seen=new Map();
  const id=value=>value.split(/\s+/).map(token=>{
    if(!seen.has(token)) seen.set(token,'id'+seen.size);
    return seen.get(token);
  }).join(' ');
  const walk=node=>{
    if(typeof node==='string') return node;
    if(Array.isArray(node)) return node.map(walk);
    if(!node) return node;
    if(node.tag) return {...node,attributes:Object.fromEntries(Object.entries(node.attributes).map(([k,v])=>
      [k,ID_ATTRIBUTES.includes(k)?id(v):v])),children:node.children.map(walk)};
    return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
  };
  return walk(tree);
}
// Whitespace-only text at the edges of an element's children is template formatting of the shared Svelte primitives
// (it does not render); interior whitespace is kept.
function trimEdges(children) {
  while(typeof children[0]==='string' && children[0].trim()==='') children.shift();
  while(typeof children.at(-1)==='string' && children.at(-1).trim()==='') children.pop();
  return children;
}
export function snapshot(target) {
  const extras=[...document.body.children].filter(node=>node!==target);
  return stableIds({root:trimEdges([...target.childNodes].map(normalize).filter(v=>v!==null && v!=='')),portals:extras.map(normalize)});
}

/**
 * Render one framework's component and replay steps.
 * @param framework 'react' | 'svelte'
 * @param component the original React component or the Svelte port
 * @param props (framework, log) => props
 * @param steps [[label, async ({target, dispatch, update, query, log, framework}) => void]]
 * @param options {context: Map for Svelte, wrap: (React, element) => element}
 */
export async function run(framework,component,props,steps=[],options={}) {
  const target=document.createElement('div');
  document.body.append(target);
  const log=[];
  const record=[];
  let update,destroy;
  const {React,createRoot,act}=framework==='react'?await react():{};
  const settle=async()=>{
    if(framework==='react') await act(async()=>{await Promise.resolve();});
    else {await Promise.resolve();flushSync();}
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
    const instance=mountComponent(component,target,props(framework,log),options.context?.());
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

/** Run both frameworks and return [expected, actual]. */
export async function both(original,port,props,steps,options={}) {
  const expected=await run('react',original,props,steps,options.react);
  const actual=await run('svelte',port,props,steps,options.svelte);
  if(process.env.PARITY_DEBUG) console.log(JSON.stringify({expected,actual},null,1));
  return [expected,actual];
}

/** A `useX` hook over a fixed value, called with a selector, for both frameworks. */
export const hook=value=>select=>select(value);
/** A `useX` hook over an observable ({getSnapshot, subscribe}) for either framework. */
export function observe(source,framework,React) {
  if(framework==='react') return (select)=>select(React.useSyncExternalStore(source.subscribe,source.getSnapshot));
  return bindSnapshotSelector(source);
}
/** Interpolating translator over a dictionary. */
export const translator=dict=>(key,args={})=>{
  const text=dict[key];
  if(text===undefined) return key;
  return text.replace(/\{(\w+)\}/g,(token,name)=>name in args?String(args[name]):token);
};

/**
 * Child slots for a component under test. The Svelte side renders through the product's slot dispatcher
 * (boundRenderSlot + ForwardSlot) over a host whose entries are probes; the React side stands in for the original
 * ui-slots dispatcher with the same anchor and probe markup. `slots` maps slot name to {kind, entries: [label]}.
 */
import {boundRenderSlot} from '../../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../../app/src/slot-elements.js';
import SlotProbe from '../SlotProbe.svelte';
export function childSlots(module,slots) {
  const children=Object.fromEntries(Object.entries(slots).map(([name,{kind}])=>[name,{kind,scope:'root'}]));
  const entriesFor=name=>(slots[name]?.entries ?? []).map(label=>({module:'probe',options:{id:label},component:SlotProbe,inject:()=>({label})}));
  const host={root:createSnapshotStore({props:{},hooks:{},keyedHooks:{}}),getVersion:()=>0,subscribe:()=>()=>{},
    specOf:key=>children[key],entriesOf:entriesFor,entriesOfSlot:entriesFor,isLive:()=>true,storeOf:()=>undefined,
    subscribeFactory:()=>()=>{},getFactoryVersion:()=>0,factoryOf:()=>undefined,isFactoryLive:()=>false,factoryStoreOf:()=>undefined,
    retainFactoryOccurrence:()=>()=>{}};
  const caller={module,children};
  return {
    renderSlot(framework,React,owners) {
      if(framework==='svelte') {
        const render=boundRenderSlot(host,caller);
        return (key,owner,opts)=>{owners?.push([key,Object.keys(owner).sort()]);return render(key,owner,opts);};
      }
      return (key,owner)=>{
        owners?.push([key,Object.keys(owner).sort()]);
        const entries=slots[key]?.entries ?? [];
        const anchor=(attributes,...children)=>React.createElement('div',{...attributes,style:{display:'contents'}},...children);
        const probe=label=>React.createElement('b',{'data-entry':label},label);
        if(slots[key]?.kind==='list') return anchor({'data-slot':key},...entries.map(label=>anchor({'data-plugin':'probe','data-slot-item':'',key:label},probe(label))));
        return anchor({'data-plugin':entries.length?'probe':module,'data-slot':key},...entries.map(probe));
      };
    },
    context:()=>new Map([[slotEnvironment,{host,binding:{key:undefined,props:{},hooks:{},keyedHooks:{}}}]]),
  };
}

/**
 * A recording plugin context for register.js parity: runs `mount(ctx)` and returns what it registered (slot
 * definitions without components, effect labels, locale namespaces, injected services, remote mounts), with the
 * registered component names so the original's React components can be matched to the ports by name.
 */
export async function recordMount(mount,{services=['remote.connectors','remote.mcpManager']}={}) {
  const events=[];
  const scope=(label)=>({
    effect(fn,name){events.push(['effect',label,name]);const cleanup=fn();return cleanup;},
    on(name){events.push(['on',label,name]);return ()=>{};},
    locale:{register(ns,dicts){events.push(['locale',ns,Object.keys(dicts).sort()]);return ()=>{};},bind:ns=>key=>ns+':'+key,
      subscribe:()=>()=>{},getSnapshot:()=>({active:'en'})},
    remote:new Proxy({$on(name){events.push(['remote.$on',name]);return ()=>{};},
      async $mount(contribution){events.push(['remote.$mount',typeof contribution]);return async()=>{events.push(['remote.unmount']);};}},
      {get:(target,key)=>key in target?target[key]:new Proxy({}, {get:()=>async()=>({ok:false})})}),
    slots:{
      inject(name,fn){events.push(['slots.inject',label,name]);const out=fn();if(out&&typeof out.next==='function'){for(const _ of out);}return ()=>{};},
      register(options,component){
        const {inject:face,label:text,store,...rest}=options;
        events.push(['slots.register',label,JSON.parse(JSON.stringify(rest)),{hasInject:typeof face==='function',hasLabel:typeof text==='function',
          hasStore:store!==undefined},(component?.name ?? '').replace(/^\$*|_?Svelte$|\[.*$/g,'')]);
        return ()=>{};
      },
    },
    inject(list,fn){events.push(['inject',list]);const child=scope('child');fn(child);return {dispose:async()=>{events.push(['inject.dispose']);}};},
  });
  const ctx=scope('root');
  const dispose=await mount(ctx);
  await dispose?.();
  return events;
}
