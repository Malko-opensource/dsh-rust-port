import assert from 'node:assert/strict';
import {JSDOM} from 'jsdom';

const dom=new JSDOM('<!doctype html><body/>',{url:'https://fixture.invalid/'});
for(const key of ['window','document','navigator','customElements','Node','Text','Element','HTMLElement','Comment','Document','DocumentFragment','MutationObserver'])
  Object.defineProperty(globalThis,key,{configurable:true,value:dom.window[key]});
const {createElement}=await import('react'),{createRoot}=await import('react-dom/client');
const {flushSync}=await import('react-dom'),{mountComponent}=await import('./mount.js');
function shape(node){
  if(node.nodeType===3)return node.data;
  return [node.namespaceURI,node.localName,[...node.attributes].map(a=>[a.namespaceURI,a.name,a.value]).sort(),
    [...node.childNodes].filter(c=>c.nodeType===1||c.nodeType===3&&c.data).map(shape)];
}
async function compare(id,name,cases,selector){
  const original=(await import('./'+id+'-react.js'))[name],converted=(await import('./'+id+'-svelte.js')).default;
  const roots=[document.createElement('main'),document.createElement('main')];
  document.body.append(...roots);
  const react=createRoot(roots[0]),render=props=>flushSync(()=>react.render(createElement(original,props)));
  render(cases[0].props);
  const port=mountComponent(converted,roots[1],cases[0].props);
  let previous;
  for(const [index,{props,reuse}] of cases.entries()){
    if(index){render(props);port.update(props);}
    assert.deepEqual(shape(roots[1]),shape(roots[0]),id+' '+index);
    const current=roots.map(r=>r.querySelector(selector));
    for(const n of current)assert.ok(n);
    if(previous)for(let i=0;i<current.length;i++)assert.equal(current[i]===previous[i],reuse,id+' node identity '+index);
    previous=current;
  }
  flushSync(()=>react.unmount());await port.destroy();
  for(const r of roots){assert.equal(r.children.length,0);r.remove();}
}
await compare('marks','FileMarkGlyph',[
  {props:{mark:'unstage'}},{props:{mark:'unstage'},reuse:true},{props:{mark:'restore'},reuse:false},
  {props:{mark:'unviewed'},reuse:false},{props:{mark:'unstage'},reuse:false}
],'svg > *');
await compare('branch','View',[
  {props:{state:'first'}},{props:{state:'second'},reuse:true},{props:{state:'third'},reuse:true},{props:{state:'first'},reuse:true}
],'path');
await compare('guards','View',[
  {props:{kind:'off'}},{props:{kind:'line'},reuse:false},{props:{kind:'dot'},reuse:true},{props:{kind:'off'},reuse:false}
],':scope > *');
await compare('checks','CheckGlyph',[
  {props:{state:'failure'}},{props:{state:'pending',size:19},reuse:true},{props:{state:'cancelled',size:undefined},reuse:true},
  {props:{state:'success',size:14},reuse:false},{props:{state:'success',size:20},reuse:true},
  {props:{state:'neutral',size:16},reuse:false}
],'svg > :last-child');
await compare('shortcut','ShortcutIcon',[
  {props:{kind:'error',className:'error'}},{props:{kind:'error',className:'changed'},reuse:true},
  {props:{kind:'success',className:''},reuse:false},{props:{kind:'edit',className:undefined},reuse:false},
  {props:{kind:'edit',className:'edit'},reuse:true},{props:{kind:'error',className:'error'},reuse:false}
],':scope > svg');
dom.window.close();
