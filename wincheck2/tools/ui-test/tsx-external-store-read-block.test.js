import {createElement,act} from 'react';
import {createRoot} from 'react-dom/client';
import {it,expect,vi} from 'vitest';
import {flushSync,tick} from 'svelte';
import ReadBlock,{DEFAULT_READ_MAX_LINES} from '../../app/src/markdown/ReadBlock.svelte';
import {ReadBlock as Reference,DEFAULT_READ_MAX_LINES as referenceCap} from '../../upstream/adapters/packages/client/ui-primitives/src/client/ReadBlock.tsx';
import {readBlockLabels as labels} from '../../upstream/adapters/packages/client/ui-primitives/tests/labels.client.ts';
import {mountComponent} from './mount.svelte.js';

it.runIf(process.platform==='win32')('ReadBlock matches the original line window, controls, update and clipboard over its mounted lifetime',async()=>{
  const targets=[0,1].map(()=>document.body.appendChild(document.createElement('div')));
  const original=createRoot(targets[0]);
  let view;
  const previous=Object.getOwnPropertyDescriptor(navigator,'clipboard'),writes=[];
  Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{writes.push(text);}}});
  const lines=Array.from({length:8},(_,i)=>({number:998+i,text:'source '+(i+1)}));
  const initial={lines,totalLines:16,maxLines:3,label:'notes',labels};
  const buttons=t=>[...t.querySelectorAll('button')].map(b=>[b.textContent,b.getAttribute('aria-label'),b.getAttribute('aria-pressed'),b.getAttribute('aria-expanded')]);
  function state(t){
    const block=t.querySelector('[data-read]');
    return [block.textContent,block.style.getPropertyValue('--dsl-read-gutter'),block.getAttribute('data-code-wrap'),buttons(t),
      [...block.querySelectorAll('[aria-hidden="true"]')].filter(el=>el.tagName==='SPAN').map(el=>el.textContent)];
  }
  async function equal(){
    await tick();flushSync();
    expect(state(targets[1])).toEqual(state(targets[0]));
  }
  async function click(label){
    await act(async()=>{
      for(const t of targets){
        const b=[...t.querySelectorAll('button')].find(el=>el.getAttribute('aria-label')===label);
        expect(b).toBeTruthy();b.click();
      }
    });
    await equal();
  }
  try{
    expect(DEFAULT_READ_MAX_LINES).toBe(referenceCap);
    await act(async()=>{original.render(createElement(Reference,initial));});
    view=mountComponent(ReadBlock,targets[1],initial);
    await equal();
    expect(state(targets[0])[1]).toBe('4ch');
    await click(labels.expandAria(5));expect(targets[1].textContent).toContain('source 5');
    await click(labels.wrapLabel);expect(targets[1].querySelector('[data-read]').getAttribute('data-code-wrap')).toBe('true');
    await click(labels.copy);
    expect(writes).toEqual([lines.map(l=>l.text).join('\n'),lines.map(l=>l.text).join('\n')]);
    const next={...initial,lines:[],totalLines:0,label:'empty'};
    await act(async()=>{original.render(createElement(Reference,next));});
    view.update(next);
    await equal();
    expect(buttons(targets[1]).some(b=>[labels.copy,labels.copied].includes(b[1]))).toBe(false);
  }finally{
    await act(async()=>original.unmount());
    if(view)await view.destroy();
    for(const t of targets)t.remove();
    if(previous)Object.defineProperty(navigator,'clipboard',previous);else Reflect.deleteProperty(navigator,'clipboard');
  }
});

it.runIf(process.platform==='win32')('a visible ReadBlock receives the pinned lazy grammar and repaints its tokens without a prop update',async()=>{
  const observed=new Map();
  class Observer{
    constructor(callback){this.callback=callback;}
    observe(el){observed.set(el,this);}
    unobserve(el){observed.delete(el);}
    disconnect(){for(const [el,owner] of observed)if(owner===this)observed.delete(el);}
  }
  vi.stubGlobal('IntersectionObserver',Observer);
  const targets=[0,1].map(()=>document.body.appendChild(document.createElement('div')));
  const react=createRoot(targets[0]),props={lang:'python',lines:[{number:1,text:'print(1)'}],totalLines:1,labels};
  const tokens=t=>[...t.querySelectorAll('[data-read] span[style]')].map(n=>[n.textContent,n.style.cssText]);
  let view;
  try{
    await act(async()=>react.render(createElement(Reference,props)));
    view=mountComponent(ReadBlock,targets[1],props);
    await vi.waitFor(()=>expect(observed.size).toBe(2));
    for(const t of targets)expect(tokens(t)).toEqual([]);
    await act(async()=>{
      for(const [target,owner] of [...observed])owner.callback([{target,isIntersecting:true}],owner);
    });
    await vi.waitFor(()=>{
      for(const t of targets)expect(tokens(t).length).toBeGreaterThan(1);
      expect(tokens(targets[1])).toEqual(tokens(targets[0]));
    },{timeout:5000});
    expect(observed.size).toBe(0);
  }finally{
    await act(async()=>react.unmount());
    if(view)await view.destroy();
    for(const t of targets)t.remove();
    vi.unstubAllGlobals();
  }
});
