// Shared parity harness for the experimental client UI ports: renders the ORIGINAL React component (from the runnable
// original install, with its own React copy) and the Svelte port with the same props, then compares normalized DOM
// (tag tree, attributes, text, ARIA, CSS module local names), including nodes portaled to document.body, after the
// initial render and after each scripted step.
import {readFileSync,readdirSync} from 'node:fs';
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
/** Property a step sets with `mark` to follow one DOM node's identity across steps. */
const MARK=Symbol('parity mark');
/** Mark the node `selector` matches; the snapshot shows `:mark` on it while the same node stays in the document. */
export const mark=(selector,label)=>async({query})=>{const node=query(selector);if(!node)throw Error('no '+selector);node[MARK]=label;};
export function normalize(node) {
  if(node.nodeType===3) return node.data;
  if(node.nodeType!==1) return null;
  const attributes={};
  for(const {name,value} of [...node.attributes].sort((a,b)=>a.name<b.name?-1:1)) {
    // React writes class="" for an empty className and Svelte leaves the attribute out; neither styles anything.
    if(name==='class' && value.trim()==='') continue;
    attributes[name]=name==='class'?normalClass(value):name==='style'?normalStyle(value):value;
  }
  // Live state the attributes do not carry: form values, checked state, focus, and followed identity.
  // React DOM mirrors a controlled input's value into its `value` attribute and Svelte sets only the property; the live
  // value is what renders and submits, so it is compared instead of the attribute.
  if(node instanceof HTMLInputElement || node instanceof HTMLTextAreaElement || node instanceof HTMLSelectElement) {
    delete attributes.value;
    attributes[':value']=node.value;
    // The default (the `value` attribute, or a textarea's text) is what a native form reset restores; compared apart.
    if(!(node instanceof HTMLSelectElement)) attributes[':defaultValue']=node.defaultValue;
  }
  if(node instanceof HTMLInputElement && (node.type==='checkbox' || node.type==='radio')) {
    // React mirrors the first checked state into the `checked` attribute as well; the live state is compared.
    delete attributes.checked;
    attributes[':checked']=String(node.checked);
    attributes[':defaultChecked']=String(node.defaultChecked);
  }
  if(node===document.activeElement) attributes[':focused']='true';
  if(node[MARK]!==undefined) attributes[':mark']=node[MARK];
  const children=[];
  // A textarea's text is its default value, compared above as `:defaultValue` next to the live `:value`.
  if(node instanceof HTMLTextAreaElement) return {tag:'textarea',attributes,children};
  for(const child of node.childNodes) {
    const value=normalize(child);
    if(value===null || value==='') continue;
    if(typeof value==='string' && typeof children.at(-1)==='string') children[children.length-1]+=value;
    else children.push(value);
  }
  return {tag:node.tagName.toLowerCase(),attributes,children:trimEdges(children)};
}
// Only framework-generated ids differ by design: React useId mints `_r_<n>_`, Svelte $props.id() mints `c<n>`. Svelte's
// counter is started at a fixed six-digit value for each render (see `run`), so its tokens have a fixed width even when
// a component appends text (`dsh_plugin_art_c900001a`). Each token is renamed by first-seen order, but only where a
// generated id or a reference to one stands: id and id-reference attributes, the `name` of a radio button when it is a
// generated id as a whole (a generated radio group), `#` links, `url(#…)` fragment references, and CSS anchor names:
// `anchor-name`, `position-anchor` and `anchor(--…)`, a custom property the original stylesheets use as an anchor name
// (ANCHOR_CARRIERS). Values, paths, literal
// names, other custom properties, URLs and text keep their characters, so they are compared as written.
const SVELTE_ID_START=900000;
const ORIGINAL_PACKAGES='/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages';
// A Svelte component that needs several ids derives them from its one $props.id() as `<id>x<n>` (React mints one
// useId each); a derived id counts as its own generated id.
const TOKEN=String.raw`(?:_r_[0-9a-z]+_|c9\d{5}(?:x\d+)?)`;
const GENERATED_ID=new RegExp(TOKEN,'g');
const WHOLE_TOKEN=new RegExp('^'+TOKEN+'$');
// Attributes whose value is an id or a space-separated list of ids, which components may extend (`${id}-message`).
const ID_ATTRIBUTES=new Set(['id','for','headers','list','form','popovertarget','anchor','aria-labelledby','aria-describedby',
  'aria-controls','aria-owns','aria-activedescendant','aria-details','aria-errormessage','aria-flowto']);
const SVG_REFERENCES=new Set(['fill','stroke','clip-path','mask','filter','marker-start','marker-mid','marker-end']);
const URL_REFERENCE=new RegExp(String.raw`url\(#[^)]*?`+TOKEN+String.raw`[^)]*\)`,'g');
const DASHED_IDENT=new RegExp(String.raw`--[A-Za-z0-9_-]*?`+TOKEN+String.raw`[A-Za-z0-9_-]*`,'g');
const ANCHOR_PROPERTY=/^(?:anchor-name|position-anchor)$/;
// Custom properties the original stylesheets use as anchor names (`anchor-name: var(--x)`, `position-anchor: var(--x)`),
// read from the CSS of the original packages, so a component hands an anchor name through them.
const ANCHOR_CARRIERS=(()=>{
  const carriers=new Set();
  const visit=dir=>{
    for(const entry of readdirSync(dir,{withFileTypes:true})) {
      if(entry.name==='node_modules' || entry.name.startsWith('.')) continue;
      const path=dir+'/'+entry.name;
      if(entry.isDirectory()) visit(path);
      else if(entry.name.endsWith('.css'))
        for(const match of readFileSync(path,'utf8').matchAll(/(?:anchor-name|position-anchor)\s*:\s*var\(\s*(--[A-Za-z0-9_-]+)/g)) carriers.add(match[1]);
    }
  };
  visit(ORIGINAL_PACKAGES);
  return carriers;
})();
const ANCHOR_FUNCTION=/anchor\(\s*--[A-Za-z0-9_-]+/g;
export function stableIds(tree) {
  const seen=new Map();
  const tokens=value=>value.replace(GENERATED_ID,token=>{
    if(!seen.has(token)) seen.set(token,'gen'+seen.size);
    return seen.get(token);
  });
  const anchors=value=>value.replace(DASHED_IDENT,tokens);
  // A style's declarations, split on `;` outside parentheses, as [property, value] pairs (value null without a colon).
  const declarations=value=>value.split(/;(?![^(]*\))/).map(declaration=>{
    const colon=declaration.indexOf(':');
    return colon<0 ? [declaration,null] : [declaration.slice(0,colon),declaration.slice(colon+1)];
  });
  // Only anchor names and fragment references are renamed.
  const style=value=>declarations(value).map(([head,rest])=>{
    if(rest===null) return head;
    const property=head.trim();
    const reference=ANCHOR_PROPERTY.test(property) || ANCHOR_CARRIERS.has(property);
    const renamed=reference ? anchors(rest) : rest.replace(ANCHOR_FUNCTION,anchors);
    return head+':'+renamed.replace(URL_REFERENCE,tokens);
  }).join(';');
  const rename=(name,value,node)=>{
    if(ID_ATTRIBUTES.has(name)) return tokens(value);
    if(name==='name') return node.tag==='input' && node.attributes.type==='radio' && WHOLE_TOKEN.test(value) ? tokens(value) : value;
    if((name==='href' || name==='xlink:href') && value.startsWith('#')) return tokens(value);
    if(SVG_REFERENCES.has(name)) return value.replace(URL_REFERENCE,tokens);
    if(name==='style') return style(value);
    return value;
  };
  const walk=node=>{
    if(typeof node==='string') return node;
    if(Array.isArray(node)) return node.map(walk);
    if(!node) return node;
    if(node.tag) return {...node,attributes:Object.fromEntries(Object.entries(node.attributes).map(([k,v])=>[k,rename(k,v,node)])),children:node.children.map(walk)};
    return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
  };
  return walk(tree);
}
// Whitespace-only text at the edges of an element's children is template formatting: Svelte collapses the line breaks
// between a template's top-level nodes (and those of the shared primitives) into one space, which does not render.
// Interior whitespace and whitespace inside text are kept.
const formatting=value=>typeof value==='string' && value.trim()==='';
function trimEdges(children) {
  while(formatting(children[0])) children.shift();
  while(formatting(children.at(-1))) children.pop();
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
    (globalThis.__svelte ??= {}).uid=SVELTE_ID_START;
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
import {boundRenderFactorySlot} from '../../../app/src/slot-dispatch.js';
import SlotProbe from '../SlotProbe.svelte';
import FactoryProbe from './FactoryProbe.svelte';
/**
 * `factories` lists factory names that have a registered probe entry: the Svelte side renders requests of the real
 * dispatcher (boundRenderFactorySlot + FactoryOutlet) over a host whose factory definitions are probes; the React side
 * stands in for the original dispatcher's factory anchor with the same probe markup. Other names render nothing.
 */
export function childSlots(module,slots,factories=[]) {
  const children=Object.fromEntries(Object.entries(slots).map(([name,{kind}])=>[name,{kind,scope:'root'}]));
  const definitions=new Map(factories.map(name=>[name,{name,module:'probe',scope:'root',component:FactoryProbe,inject:()=>({probeFactory:name})}]));
  const entriesFor=name=>(slots[name]?.entries ?? []).map(label=>({module:'probe',options:{id:label},component:SlotProbe,inject:()=>({label})}));
  const host={root:createSnapshotStore({props:{},hooks:{},keyedHooks:{}}),getVersion:()=>0,subscribe:()=>()=>{},
    specOf:key=>children[key],entriesOf:entriesFor,entriesOfSlot:entriesFor,isLive:()=>true,storeOf:()=>undefined,
    subscribeFactory:()=>()=>{},getFactoryVersion:()=>0,isFactoryLive:name=>factories.includes(name),factoryStoreOf:()=>undefined,
    factoryOf:name=>factories.includes(name)?definitions.get(name):undefined,
    retainFactoryOccurrence:()=>()=>{},reportFactoryError:(name,definition,error)=>{throw error;}};
  const caller={module,children};
  return {
    renderFactorySlot(framework,React) {
      if(framework==='svelte') return boundRenderFactorySlot(caller);
      return (name,props)=>{
        if(!factories.includes(name)) return null;
        const data=JSON.stringify(Object.fromEntries(Object.entries(props).filter(([,v])=>typeof v!=='function').sort(([a],[b])=>a<b?-1:1)));
        return React.createElement('div',{'data-plugin':'probe','data-slot-factory':name,style:{display:'contents'}},
          React.createElement('i',{'data-factory':name,'data-props':data}));
      };
    },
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
