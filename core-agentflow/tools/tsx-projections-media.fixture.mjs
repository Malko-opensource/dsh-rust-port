import assert from 'node:assert/strict';
import {JSDOM} from 'jsdom';
const dom=new JSDOM('<!doctype html><body/>',{url:'https://fixture.invalid/'});
for(const key of ['window','document','navigator','customElements','Node','Text','Element','HTMLElement','Comment','Document','DocumentFragment','MutationObserver'])
  Object.defineProperty(globalThis,key,{configurable:true,value:dom.window[key]});
const {createElement}=await import('react');
const {createRoot}=await import('react-dom/client');
const {flushSync:reactFlush}=await import('react-dom');
const {flushSync:svelteFlush}=await import('svelte');
const {mountComponent}=await import('./mount.js');
const {ContextMenuApplicationIcon:Original}=await import('./media.js'),{default:Converted}=await import('./ContextMenuApplicationIcon.js');
const {Screen}=await import('./slots.js'),{default:ConvertedScreen}=await import('./Screen.js');
function pair(Source,Port,props){
  const nodes=[document.createElement('main'),document.createElement('main')];
  document.body.append(...nodes);
  const react=createRoot(nodes[0]);
  const render=p=>reactFlush(()=>react.render(createElement(Source,p)));
  render(props);
  const svelte=mountComponent(Port,nodes[1],props);
  const shape=n=>n.nodeType===3?n.textContent:[n.localName,[...n.attributes].map(a=>[a.name,a.value]).sort(),
    [...n.childNodes].filter(c=>c.nodeType===1||c.nodeType===3&&c.data).map(shape)];
  const compare=()=>assert.deepEqual(shape(nodes[1]),shape(nodes[0]));
  compare();
  return {nodes,update(p){render(p);svelte.update(p);compare();},
    fail(){for(const [i,n] of nodes.entries())(i?svelteFlush:reactFlush)(()=>n.querySelector('img').dispatchEvent(new dom.window.Event('error')));compare();},
    async close(){reactFlush(()=>react.unmount());await svelte.destroy();nodes.forEach(n=>n.remove());}};
}
const initial={icon:{src:'/one'}};
const a=pair(Original,Converted,initial),b=pair(Original,Converted,initial);
a.fail();assert.equal(a.nodes[1].textContent,'fallback');assert.ok(b.nodes[1].querySelector('img'));
a.update({icon:{src:'/two'}});assert.ok(a.nodes[1].querySelector('img'));
a.update(initial);assert.equal(a.nodes[1].textContent,'fallback');
await a.close();await b.close();
const reset=pair(Original,Converted,initial);assert.ok(reset.nodes[1].querySelector('img'));await reset.close();
const slots=pair(Screen,ConvertedScreen,{label:'first'});slots.update({label:'second'});assert.equal(slots.nodes[1].textContent,'second');await slots.close();
dom.window.close();
