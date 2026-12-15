import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync,tick} from 'svelte';
import {expect,it} from 'vitest';
import {ImagePreview as Original} from '../../upstream/tsx-projections/packages/client/ui-primitives/src/client/ImagePreview.tsx';
import {ImagePreview as Converted} from '../../app/src/projected-ui/packages/client/ui-primitives/src/client/ImagePreview/index.js';
import Markdown from '../../app/src/markdown/Markdown.svelte';
import {markdownDelegate} from '../../app/src/markdown/delegate.js';
import {markdownLabels} from '../../upstream/adapters/packages/client/ui-primitives/tests/labels.client.ts';
import {mountComponent} from './mount.svelte.js';

it.runIf(process.platform==='win32')('inline image status and node replacement match the pinned source across loads, errors and prop updates',async()=>{
  const react=document.body.appendChild(document.createElement('div')),svelte=document.body.appendChild(document.createElement('div'));
  const previous=globalThis.IS_REACT_ACT_ENVIRONMENT;globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const root=createRoot(react),props={src:'/one.png',alt:'One',loadingLabel:'Loading',failedLabel:'Failed'};
  let converted;
  const render=patch=>{
    Object.assign(props,patch);
    act(()=>root.render(React.createElement(Original,props)));
    if(converted)converted.update(patch);else converted=mountComponent(Converted,svelte,props);
  };
  const snapshot=host=>[host.querySelector('img')?.getAttribute('src'),host.querySelector('img')?.getAttribute('alt'),
    host.querySelector('img')?.getAttribute('data-ready'),host.querySelector('[role=status]')?.textContent,host.querySelectorAll('button').length];
  const equal=()=>expect(snapshot(svelte)).toEqual(snapshot(react));
  function dispatch(type){act(()=>react.querySelector('img')?.dispatchEvent(new Event(type)));flushSync(()=>svelte.querySelector('img')?.dispatchEvent(new Event(type)));equal();}
  try{
    render({});equal();const old=svelte.querySelector('img');render({alt:'Changed'});equal();expect(svelte.querySelector('img')).toBe(old);
    dispatch('error');expect(svelte.querySelector('img')).toBeNull();render({failedLabel:'Unavailable'});equal();
    render({src:'/two.png'});equal();expect(svelte.querySelector('img')).not.toBe(old);
    flushSync(()=>old.dispatchEvent(new Event('error')));equal();dispatch('load');render({alt:'Ready'});equal();
  }finally{act(()=>root.unmount());await converted?.destroy();react.remove();svelte.remove();globalThis.IS_REACT_ACT_ENVIRONMENT=previous;}
});

it.runIf(process.platform==='win32')('normal Markdown opens its draggable image in a focus-restoring dialog and replaces failure state on a new source',async()=>{
  const target=document.body.appendChild(document.createElement('div'));
  const words={open:'Open image',loading:'Loading',failed:'Unavailable',close:'Close',dialog:'Full image'};
  const context=new Map([[markdownDelegate,()=>({fileImages:{labels:words,resolve:()=>undefined}})]]);
  const text=url=>'![diagram](https://example.invalid/'+url+'.png)';
  const view=mountComponent(Markdown,target,{text:text('one'),streaming:false,labels:markdownLabels},context);
  try{
    await tick();const opener=target.querySelector('button[aria-label="Open image: diagram"]');
    expect(opener).toBeTruthy();expect(opener.querySelector('img').draggable).toBe(true);
    opener.focus();flushSync(()=>opener.click());await tick();
    const dialog=document.querySelector('[role=dialog][aria-label="Full image"]');
    expect(dialog.querySelector('img').alt).toBe('diagram');expect(document.activeElement).toBe(dialog.querySelector('button'));
    flushSync(()=>document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true})));
    await tick();expect(dialog.isConnected).toBe(false);expect(document.activeElement).toBe(opener);
    flushSync(()=>opener.querySelector('img').dispatchEvent(new Event('error')));expect(target.textContent).toContain('Unavailable · diagram');
    view.update({text:text('two')});await tick();expect(target.querySelector('img')?.getAttribute('src')).toContain('/two.png');
  }finally{await view.destroy();target.remove();}
});
