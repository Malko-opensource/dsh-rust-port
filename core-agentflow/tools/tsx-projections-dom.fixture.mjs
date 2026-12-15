// Executed by tsx-projections.test.mjs in an isolated browser-condition Node process.
import assert from 'node:assert/strict';
import {JSDOM} from 'jsdom';

const dom=new JSDOM('<!doctype html><body><main></main><main></main></body>',{url:'https://fixture.invalid/'});
for(const key of ['window','document','navigator','customElements','Node','Text','Element','HTMLElement','Comment','Document','DocumentFragment','MutationObserver']){
  Object.defineProperty(globalThis,key,{configurable:true,value:dom.window[key]});
}
const {createElement}=await import('react');
const {createRoot}=await import('react-dom/client');
const {flushSync}=await import('react-dom');
const {mountComponent}=await import('./mount.js');
const {List}=await import('./original.js');
const {default:Converted}=await import('./converted.js');
const [reactTarget,svelteTarget]=document.querySelectorAll('main');
const reference=createRoot(reactTarget);
let target;
function shape(node){
  if(node.nodeType===3)return node.data;
  const attrs=[...node.attributes].map(a=>[a.name,a.value]).sort(([a],[b])=>a.localeCompare(b));
  return [node.namespaceURI,node.localName,attrs,[...node.childNodes].filter(n=>n.nodeType===1||n.nodeType===3).map(shape)];
}
function observed(node){
  const copy=node.cloneNode(true),walker=document.createTreeWalker(copy,dom.window.NodeFilter.SHOW_COMMENT);
  const comments=[];
  while(walker.nextNode())comments.push(walker.currentNode);
  for(const comment of comments)comment.remove();
  copy.normalize();
  return shape(copy);
}
function update(order,label,value){
  const props={order,label,value};
  flushSync(()=>reference.render(createElement(List,props)));
  if(target)target.update(props);
  else target=mountComponent(Converted,svelteTarget,props);
  assert.deepEqual(observed(svelteTarget),observed(reactTarget));
}
try{
  update('first','a',-0);
  const row=(parent,id)=>parent.querySelector('[data-id="'+id+'"]');
  assert.equal(reactTarget.firstElementChild.textContent,'start01a0ba1end');
  const parents=[reactTarget,svelteTarget],rows=parents.map(el=>[row(el,'1'),row(el,'b')]);
  update('reverse','changed',true);
  for(const [i,el] of parents.entries()){
    assert.equal(el.querySelector('section').getAttribute('class'),'active changed');
    assert.deepEqual([...el.querySelectorAll('p')].map(n=>n.dataset.id),['b','1']);
    assert.equal(row(el,'1'),rows[i][0]);assert.equal(row(el,'b'),rows[i][1]);
    assert.equal(el.querySelector('span').title,'changed');
    assert.equal(el.querySelector('svg').getAttribute('aria-label'),'changed');
    assert.equal(el.querySelector('stop').getAttribute('stop-color'),'red');
    assert.equal(el.querySelector('linearGradient').getAttribute('gradientUnits'),'userSpaceOnUse');
    assert.equal(el.querySelector('clipPath').namespaceURI,'http://www.w3.org/2000/svg');
    assert.equal(el.querySelector('circle').getAttribute('clip-path'),'url(#crop)');
  }
  update('reverse','changed',false);
  assert.equal(reactTarget.querySelector('span'),null);
  for(const el of parents)assert.equal(el.querySelector('svg').hasAttribute('class'),false);
  update('empty','unused',0n);
  for(const el of parents)for(const tag of ['section','svg'])assert.equal(el.querySelector(tag).getAttribute('class'),'');
  for(const el of parents){
    assert.equal(el.querySelector('stop').getAttribute('stop-color'),'blue');
    assert.equal(el.querySelector('rect').getAttribute('width'),'1');
  }
  assert.equal(reactTarget.firstElementChild.textContent,'start0end');
  update('empty','unused','');
  assert.equal(reactTarget.firstElementChild.textContent,'startend');
  update('first','back',null);
  for(const [i,el] of parents.entries())assert.notEqual(row(el,'1'),rows[i][0]);
  update('empty','again',false);
  for(const el of parents){
    assert.equal(el.querySelector('section').getAttribute('class'),'');
    assert.equal(el.querySelector('svg').hasAttribute('class'),false);
  }
}finally{
  flushSync(()=>reference.unmount());
  if(target)await target.destroy();
  dom.window.close();
}
