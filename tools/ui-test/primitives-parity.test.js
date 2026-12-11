// Renders each pinned original React primitive (from the runnable original install, with its own React copy)
// and its Svelte port with the same props, then compares normalized DOM: tag tree, attributes, text and ARIA,
// including nodes portaled to document.body, after the initial render and after each scripted interaction.
// Run: npm run test:ui -- tools/ui-test/primitives-parity.test.js   (or node --test tools/ui-primitives-parity.test.mjs)
import {afterEach,beforeAll,describe,expect,it} from 'vitest';
import {createRawSnippet,flushSync} from 'svelte';
import {mountComponent} from './mount.svelte.js';
import {parityCases,ORIGINAL_CLIENT} from './primitives-parity-cases.js';

const ORIGINAL_PACKAGE=ORIGINAL_CLIENT.replace(/src\/client\/$/,'');
// Static glob so Vite transforms the original TSX and CSS modules (a computed import() would bypass it).
const originals=import.meta.glob('../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/**/*.{ts,tsx}');
const originalModule=path=>{
  const load=originals['../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/'+path];
  if(!load) throw Error('no original '+path);
  return load();
};
let React, createRoot, act;
beforeAll(async()=>{
  React=(await import(/* @vite-ignore */ORIGINAL_PACKAGE+'node_modules/react/index.js')).default;
  act=React.act;
  ({createRoot}=await import(/* @vite-ignore */ORIGINAL_PACKAGE+'node_modules/react-dom/client.js'));
  globalThis.__parityReact={act};
  if(React.version!=='19.3.1') throw Error('unexpected original React '+React.version);
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
});
afterEach(()=>{document.body.replaceChildren();});

// CSS module classes differ only by the file-path hash: `_<local>_<hash>` -> `<local>`.
const moduleClass=/^_(.+)_[0-9a-f]{6}$/;
function normalClass(value) {
  return value.split(/\s+/).filter(Boolean).map(token=>token.replace(moduleClass,'$1')).join(' ');
}
// Generated ids differ by framework (React useId `_r_0_`, Svelte $props.id() `c1`); compare their roles only.
const generatedId=/_r_[0-9a-z]+_|«r[0-9a-z]+»|:r[0-9a-z]+:|\bc\d+\b|\bs\d+\b/g;
const idAttributes=new Set(['id','for','aria-controls','aria-labelledby','aria-describedby','aria-activedescendant','aria-owns','name']);
function normalStyle(value) {
  return value.replace(/(--dsh-(?:hover-card|menu-trigger)-)[\w-]+/g,'$1ID').replace(generatedId,'ID').split(';').map(part=>part.trim()).filter(Boolean).map(part=>{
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
  return {tag:node.tagName.toLowerCase(),attributes,children};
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
  if(isPair(value)) return 'reactElement' in value ? value.reactElement(React) : value.react;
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
  // References to ids outside the snapshot (a closed tooltip's describedby) keep only their role.
  const unresolved=node=>{
    if(typeof node!=='object' || node===null) return;
    for(const name of Object.keys(node.attributes)) {
      if(idAttributes.has(name)) node.attributes[name]=node.attributes[name].replace(generatedId,'ID');
    }
    node.children.forEach(unresolved);
  };
  trees.forEach(unresolved);
}
function snapshot(target) {
  const extras=[...document.body.children].filter(node=>node!==target);
  const root=[...target.childNodes].map(normalize).filter(v=>v!==null && v!=='');
  const portals=extras.map(normalize);
  renameIds([...root,...portals]);
  return {root,portals};
}

async function run(framework,entry,component) {
  const target=document.createElement('div');
  document.body.append(target);
  const log=[];
  const props=entry.props(log);
  const record=[];
  let update,destroy;
  if(framework==='react') {
    const root=createRoot(target);
    let current=reactValue(props);
    const wrap=entry.reactWrap?.(React);
    update=next=>{
      current={...current,...reactValue(next)};
      const element=React.createElement(component,current);
      act(()=>root.render(wrap?wrap(element):element));
    };
    destroy=()=>act(()=>root.unmount());
    update({});
  } else {
    const instance=mountComponent(component,target,svelteValue(props),entry.context?.());
    update=next=>instance.update(svelteValue(next));
    destroy=()=>instance.destroy();
  }
  if(framework==='react') await act(async()=>{await Promise.resolve();}); else {await Promise.resolve();flushSync();}
  record.push({step:'render',...snapshot(target),log:[...log]});
  const dispatch=fn=>framework==='react'?act(fn):flushSync(fn);
  for(const [label,step] of entry.steps ?? []) {
    await step({target,dispatch,update,query:selector=>document.body.querySelector(selector),log,framework});
    if(framework==='react') await act(async()=>{await Promise.resolve();}); else {await Promise.resolve();flushSync();}
    record.push({step:label,...snapshot(target),log:[...log]});
  }
  if(framework==='react') destroy(); else await destroy();
  target.remove();
  document.body.replaceChildren();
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
      const original=loaded[entry.export ?? entry.name.split(' ')[0]];
      expect(original,'original export').toBeDefined();
      const port=(await entry.port()).default;
      const expected=await run('react',entry,original);
      expect(expected[0].root.length+expected[0].portals.length,'original rendered nothing').toBeGreaterThan(0);
      const actual=await run('svelte',entry,port);
      if(process.env.PARITY_DEBUG) console.log(entry.name,JSON.stringify(expected.map(r=>[r.step,r.portals.length,r.log])),JSON.stringify(actual.map(r=>[r.step,r.portals.length,r.log])));
      expect(actual).toEqual(expected);
    },60000);
  }
});
