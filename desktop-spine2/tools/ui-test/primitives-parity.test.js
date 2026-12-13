// Renders each pinned original React primitive (from the runnable original install, with its own React copy)
// and its Svelte port with the same props, then compares normalized DOM: tag tree, attributes, text and ARIA,
// including nodes portaled to document.body, after the initial render and after each scripted interaction.
// Run: npm run test:ui -- tools/ui-test/primitives-parity.test.js   (or node --test tools/ui-primitives-parity.test.mjs)
import {afterEach,beforeAll,describe,expect,it} from 'vitest';
import {createRawSnippet,flushSync} from 'svelte';
import {mountComponent} from './mount.svelte.js';
import {parityCases,ORIGINAL_CLIENT} from './primitives-parity-cases.js';
import {viewport} from './primitives-parity-helpers.js';

const ORIGINAL_PACKAGE=ORIGINAL_CLIENT.replace(/src\/client\/$/,'');
// Static glob so Vite transforms the original TSX and CSS modules (a computed import() would bypass it).
const originals=import.meta.glob('../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/**/*.{ts,tsx}');
const originalModule=path=>{
  const load=originals['../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/'+path];
  if(!load) throw Error('no original '+path);
  return load();
};
let React, createRoot, act;
// The module named by the running case's wrapOriginal (an original component its React props need), if any.
let wrapModule;
beforeAll(async()=>{
  React=(await import(/* @vite-ignore */ORIGINAL_PACKAGE+'node_modules/react/index.js')).default;
  act=React.act;
  ({createRoot}=await import(/* @vite-ignore */ORIGINAL_PACKAGE+'node_modules/react-dom/client.js'));
  globalThis.__parityReact={act,React};
  if(React.version!=='19.3.1') throw Error('unexpected original React '+React.version);
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  // jsdom has no ResizeObserver; an inert one lets both frameworks mount size-observing surfaces (never fires).
  globalThis.ResizeObserver??=class {observe(){} unobserve(){} disconnect(){}};
});
afterEach(()=>{document.body.replaceChildren();});

// CSS module classes differ only by the file-path hash: `_<local>_<hash>` -> `<local>`.
const moduleClass=/^_(.+)_[0-9a-f]{6}$/;
function normalClass(value) {
  return value.split(/\s+/).filter(Boolean).map(token=>token.replace(moduleClass,'$1')).join(' ');
}
// Generated ids differ by framework (React useId `_r_0_`, Svelte $props.id() `c1`, and ids a component derives from
// it as `c1x1` where React mints a second useId). Each snapshot renames them by first appearance (`G0`, `G1`, …), so
// one id reused where React mints two (or the reverse) still shows.
const generatedId=/_r_[0-9a-z]+_|«r[0-9a-z]+»|:r[0-9a-z]+:|\bc\d+(?:x\d+)?\b|\bs\d+\b/g;
function normalStyle(value) {
  return value.split(';').map(part=>part.trim()).filter(Boolean).map(part=>{
    const index=part.indexOf(':');
    return part.slice(0,index).trim()+': '+part.slice(index+1).trim();
  }).sort().join('; ');
}
function normalize(node) {
  if(node.nodeType===3) return node.data;
  if(node.nodeType!==1) return null;
  const attributes={};
  for(const {name,value} of [...node.attributes].sort((a,b)=>a.name<b.name?-1:1)) {
    attributes[name]=name==='class'?normalClass(value):name==='style'?normalStyle(value):value;
  }
  // React leaves an empty style attribute after its last property is removed; Svelte removes the attribute.
  if(attributes.style==='') delete attributes.style;
  const children=[];
  for(const child of node.childNodes) {
    const value=normalize(child);
    if(value===null || value==='') continue;
    if(typeof value==='string' && typeof children.at(-1)==='string') children[children.length-1]+=value;
    else children.push(value);
  }
  // Case-sensitive local name and, outside HTML, the element's namespace: a dropped xmlns attribute (see
  // ignoreAttributes) is redundant only while every element still lands in the same namespace.
  const tree={tag:node.localName,attributes,children};
  if(node.namespaceURI!=='http://www.w3.org/1999/xhtml') tree.namespace=node.namespaceURI;
  return tree;
}

// Element descriptors (see el() in the cases file) become a React element for the original and a raw snippet for
// the port. {react, svelte} pairs supply framework-specific values (callbacks that differ, components, refs).
const isDescriptor=value=>value!==null && typeof value==='object' && 'el' in value && 'attributes' in value;
function html(value) {
  if(typeof value==='string') return value.replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'})[c]);
  if(typeof value==='number') return String(value);
  const attributes=Object.entries(value.attributes).map(([key,v])=>' '+(key==='className'?'class':key)+'="'+html(String(v))+'"').join('');
  return '<'+value.el+attributes+'>'+value.children.map(html).join('')+'</'+value.el+'>';
}
const pairKeys=new Set(['react','reactElement','svelte']);
const isPair=value=>value!==null && typeof value==='object' && 'svelte' in value && Object.keys(value).every(k=>pairKeys.has(k));
const isPlain=value=>value!==null && typeof value==='object' && Object.getPrototypeOf(value)===Object.prototype;
function reactValue(value) {
  if(isPair(value)) return 'reactElement' in value ? value.reactElement(React,wrapModule) : value.react;
  if(isDescriptor(value)) return React.createElement(value.el,{...value.attributes},...value.children.map(reactValue));
  if(Array.isArray(value)) return value.map(reactValue);
  if(isPlain(value)) return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,reactValue(v)]));
  return value;
}
function svelteValue(value) {
  if(isPair(value)) return value.svelte;
  if(isDescriptor(value)) return createRawSnippet(()=>({render:()=>html(value)}));
  if(Array.isArray(value)) return value.map(svelteValue);
  if(isPlain(value)) return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,svelteValue(v)]));
  return value;
}

// Element ids generated per instance are renamed in document order, with every attribute that references them.
function renameIds(trees) {
  const ids=[];
  const collect=node=>{
    if(typeof node!=='object' || node===null) return;
    if(node.attributes.id && !ids.includes(node.attributes.id)) ids.push(node.attributes.id);
    node.children.forEach(collect);
  };
  trees.forEach(collect);
  const order=ids.map((id,index)=>[id,'#id'+index]).sort((a,b)=>b[0].length-a[0].length);
  const rename=node=>{
    if(typeof node!=='object' || node===null) return node;
    for(const [name,value] of Object.entries(node.attributes)) {
      let next=value;
      for(const [id,label] of order) next=next.split(id).join(label);
      node.attributes[name]=next;
    }
    node.children.forEach(rename);
    return node;
  };
  trees.forEach(rename);
}
// Every other generated id token (in references to ids outside the snapshot, CSS anchor names, custom properties) is
// renamed by first appearance in document order, attributes in name order.
function renameGenerated(trees) {
  const names=new Map();
  const rename=node=>{
    if(typeof node!=='object' || node===null) return;
    for(const [name,value] of Object.entries(node.attributes))
      node.attributes[name]=value.replace(generatedId,token=>{if(!names.has(token)) names.set(token,'G'+names.size);return names.get(token);});
    node.children.forEach(rename);
  };
  trees.forEach(rename);
}
function dropAttributes(node,names) {
  if(typeof node!=='object' || node===null) return;
  for(const name of names) delete node.attributes[name];
  node.children.forEach(child=>dropAttributes(child,names));
}
// Collapsed form used only to order portals when their DOM order is not compared.
const collapsed=tree=>JSON.stringify(tree).replace(generatedId,'ID');
function snapshot(target,ignore=[],anyPortalOrder=false) {
  const extras=[...document.body.children].filter(node=>node!==target);
  const root=[...target.childNodes].map(normalize).filter(v=>v!==null && v!=='');
  let portals=extras.map(normalize);
  if(anyPortalOrder) portals=portals.map(tree=>[collapsed(tree),tree]).sort((a,b)=>a[0]<b[0]?-1:a[0]>b[0]?1:0).map(([,tree])=>tree);
  renameIds([...root,...portals]);
  renameGenerated([...root,...portals]);
  for(const tree of [...root,...portals]) dropAttributes(tree,ignore);
  return {root,portals};
}
// Nested body portals: React appends an inner portal (a Menu inside a Modal) before its owner's, Svelte after.
// Cases with portalOrder 'any' compare body portals as a set; stacking comes from the CSS layers, not DOM order.
function portalSet(record) {
  return {...record,portals:[...record.portals].sort((a,b)=>JSON.stringify(a)<JSON.stringify(b)?-1:1)};
}

async function run(framework,entry,component) {
  if(entry.viewport) viewport.install();
  try { return await runCase(framework,entry,component); } finally { if(entry.viewport) viewport.remove(); }
}
async function runCase(framework,entry,component) {
  const target=document.createElement('div');
  document.body.append(target);
  const log=[];
  const props=entry.props(log);
  const record=[];
  let update,destroy;
  if(framework==='react') {
    const root=createRoot(target);
    let current=reactValue(props);
    update=next=>{
      current={...current,...reactValue(next)};
      const element=React.createElement(component,current);
      const wrap=entry.reactWrap?.(React,entry.wrapModule,current);
      act(()=>root.render(wrap?wrap(element):element));
    };
    destroy=()=>act(()=>root.unmount());
    update({});
  } else {
    const instance=mountComponent(component,target,svelteValue(props),entry.context?.());
    update=next=>instance.update(svelteValue(next));
    destroy=()=>instance.destroy();
  }
  // Unmount even when a step fails, so module-level state of either framework (viewport observers, timers) does
  // not leak into the next case.
  try {
    if(framework==='react') await act(async()=>{await Promise.resolve();}); else {await Promise.resolve();flushSync();}
    record.push({step:'render',...snapshot(target,entry.ignoreAttributes,entry.portalOrder==='any'),log:[...log]});
    const dispatch=fn=>framework==='react'?act(fn):flushSync(fn);
    for(const [label,step] of entry.steps ?? []) {
      await step({target,dispatch,update,query:selector=>document.body.querySelector(selector),log,framework});
      if(framework==='react') await act(async()=>{await Promise.resolve();}); else {await Promise.resolve();flushSync();}
      record.push({step:label,...snapshot(target,entry.ignoreAttributes,entry.portalOrder==='any'),log:[...log]});
    }
  } finally {
    if(framework==='react') destroy(); else await destroy();
    target.remove();
    document.body.replaceChildren();
  }
  return record;
}

describe('ui-primitives parity: original React vs Svelte port',()=>{
  for(const entry of parityCases) {
    it(entry.name,async context=>{
      let loaded;
      try { loaded=await originalModule(entry.original); } catch(error) {
        // The original install has no built lib/ for its workspace utilities. tools/ui-test/primitives-parity.config.mjs
        // resolves them to their sources; the shared ui-test config does not, so these originals cannot load there.
        if(!process.env.PRIMITIVES_PARITY_SOURCES && /Failed to resolve import "@deepseek-ai\//.test(String(error?.message))) {
          context.skip('original needs workspace sources: run with tools/ui-test/primitives-parity.config.mjs');
        }
        throw error;
      }
      wrapModule=entry.wrapOriginal?await originalModule(entry.wrapOriginal):undefined;
      entry.wrapModule=wrapModule;
      const original=loaded[entry.export ?? entry.name.split(' ')[0]];
      expect(original,'original export').toBeDefined();
      const port=(await entry.port()).default;
      const expected=await run('react',entry,original);
      if(!entry.empty) expect(expected[0].root.length+expected[0].portals.length,'original rendered nothing').toBeGreaterThan(0);
      const actual=await run('svelte',entry,port);
      if(process.env.PARITY_DEBUG==='full') console.log(entry.name,JSON.stringify(expected));
      if(process.env.PARITY_DEBUG) console.log(entry.name,JSON.stringify(expected.map((r,i)=>[r.step,r.portals.length,JSON.stringify(r)===JSON.stringify(actual[i])])));
      // compare:'log' checks only the callback log per step, for a renderer whose markup is its own (below).
      const order=entry.compare==='log'?({step,log})=>({step,log}):entry.portalOrder==='any'?portalSet:record=>record;
      expect(actual.map(order)).toEqual(expected.map(order));
    },60000);
  }
});
