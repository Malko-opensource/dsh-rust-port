// Two fresh processes exercise the server and browser exports of both renderers.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {projectionIdNormalizer} from './tsx-projections-id-dom.mjs';

const props={label:'before'};
if(process.argv[2]==='server'){
  const {createElement}=await import('react');
  const {renderToString}=await import('react-dom/server');
  const {render}=await import('svelte/server');
  const {Pair}=await import('./original.js');
  const {default:Port}=await import('./server/Pair.js');
  writeFileSync('react.html',renderToString(createElement(Pair,props)));
  writeFileSync('svelte.html',render(Port,{props}).body);
}else{
  assert.equal(process.argv[2],'client');
  const {JSDOM}=await import('jsdom');
  const dom=new JSDOM('<!doctype html><html><body><main></main><main></main></body></html>',{url:'https://fixture.invalid/'});
  const page=dom.window;
  for(const key of ['window','document','navigator','customElements','Node','Text','Element','HTMLElement','SVGElement','Comment','Document','DocumentFragment','MutationObserver','Event'])
    Object.defineProperty(globalThis,key,{configurable:true,value:page[key]});
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const {createElement,act}=await import('react'),{hydrateRoot}=await import('react-dom/client');
  const {Pair}=await import('./original.js'),{start}=await import('./client/hydrate.js');
  const [react,svelte]=document.querySelectorAll('main');
  react.innerHTML=readFileSync('react.html','utf8');svelte.innerHTML=readFileSync('svelte.html','utf8');
  const patterns=JSON.parse(readFileSync('patterns.json','utf8'));
  const normalizeReact=projectionIdNormalizer('React',patterns),normalizePort=projectionIdNormalizer('Svelte',patterns);
  function shape(node){
    if(node.nodeType===3)return node.data;
    const attrs=[...node.attributes].map(a=>[a.name,a.name==='style'?
      Array.from(node.style).sort().map(k=>[k,node.style.getPropertyValue(k),node.style.getPropertyPriority(k)]):a.value]).sort(([a],[b])=>a.localeCompare(b));
    return [node.namespaceURI,node.localName,attrs,[...node.childNodes].filter(n=>n.nodeType===1||n.nodeType===3&&n.data!=='').map(shape)];
  }
  function check(root,label){
    const shapes=[...root.querySelectorAll('svg')];assert.equal(shapes.length,2);
    const ids=shapes.map(svg=>{
      const clip=svg.querySelector('clipPath'),content=svg.querySelector('foreignObject > div');
      assert.equal(clip.namespaceURI,'http://www.w3.org/2000/svg');
      assert.equal(content.namespaceURI,'http://www.w3.org/1999/xhtml');assert.equal(content.textContent,label);
      assert.equal(content.style.width,'100%');assert.equal(content.style.height,'50%');
      assert.equal(svg.getAttribute('aria-label'),label);
      assert.equal(svg.querySelector('g').getAttribute('clip-path'),'url(#'+clip.id+')');
      assert.equal(document.getElementById(clip.id),clip);
      return clip.id;
    });
    assert.equal(new Set(ids).size,2);
    return {ids,shapes};
  }
  let reference,converted;
  try{
    const roots=[react,svelte];
    const before=roots.map(root=>check(root,'before'));
    const compare=()=>assert.deepEqual(shape(normalizePort(svelte)),shape(normalizeReact(react)));
    compare();
    await act(async()=>{reference=hydrateRoot(react,createElement(Pair,props),{onRecoverableError:error=>{throw error;}});});
    converted=start(svelte);
    function retain(label){
      for(const [i,root] of roots.entries()){
        const current=check(root,label);
        assert.deepEqual(current.ids,before[i].ids);
        for(const [j,node] of current.shapes.entries())assert.equal(node,before[i].shapes[j]);
      }
      compare();
    }
    retain('before');
    await act(async()=>{reference.render(createElement(Pair,{label:'after'}));});
    converted.update();retain('after');
    // Substituting the other mounted instance must remain observable in the comparison.
    svelte.querySelector('g').setAttribute('clip-path','url(#'+before[1].ids[1]+')');
    assert.notDeepEqual(shape(normalizePort(svelte)),shape(normalizeReact(react)));
  }finally{
    if(reference)await act(async()=>{reference.unmount();});
    if(converted)await converted.end();
    page.close();
  }
}
