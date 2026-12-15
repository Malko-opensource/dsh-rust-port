import {referenceDispatch} from './tsx-projections-slot-reference.js';
import { it, expect } from 'vitest';
import {resolve} from 'node:path';
import React, { act } from 'react';
import { createRoot } from 'react-dom/client';
import { createRawSnippet, flushSync } from 'svelte';
import SlotContent from '../../app/src/SlotContent.svelte';
import ChildOutlet from '../../app/src/ChildOutlet.svelte';
import SlotProbe from './SlotProbe.svelte';
import { mountComponent } from './mount.svelte.js';
import { boundRenderSlot, boundRenderSlotChain, selectSlot } from '../../app/src/slot-dispatch.js';

function treeOf(element) {
  if (element.nodeType === 3) return element.textContent;
  return [element.tagName,[...element.attributes].map(a=>[a.name,a.name==='style'?element.style.display:a.value]).sort(),
    [...element.childNodes].filter(n=>n.nodeType===1 || (n.nodeType===3 && n.textContent)).map(treeOf)];
}

it.runIf(process.platform==='win32')('matches the pinned React outlet for each registration kind, keyed crash cells, filter and overlay', async () => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const reference = referenceDispatch(), slotKey = 'sample';
  const source = document.createElement('div'), target = document.createElement('div');
  document.body.append(source,target);
  const original = createRoot(source);
  const make = (id,key,order,select) => ({options:{id,key,order},module:id,component:SlotProbe,select});
  const a=make('a','first',2,()=>null), b=make('b','second',1,()=> 'match');
  const dry=make('dead','lost',0);
  let spec, winners, entries, version=0, view;
  let listeners = new Set();
  const host = { specOf:()=>spec, entriesOf:()=>entries, entriesOfSlot:()=>winners,getVersion:()=>version,
    subscribe:(_key,notify)=>{listeners.add(notify);return ()=>listeners.delete(notify);} };
  const fallback = createRawSnippet(()=>({render:()=>'<i>fallback</i>'}));
  const scope = {key:'session'}, owner={label:'owner'};
  try {
    for (const [kind,opts,available,registered] of [
      ['single',{},[a],[a]], ['single',{},[],[]], ['single',{},[],[dry]],
      ['keyed',{entryKey:'second'},[a,b],[a,b]], ['keyed',{entryKey:'lost'},[a],[a,dry]],
      ['list',{},[a,b],[a,b,dry]], ['list',{only:'a'},[a,b],[a,b,dry]], ['list',{only:'absent'},[a,b],[a,b]],
      ['chain',{overlay:true},[a,b],[a,b]], ['chain',{overlay:true},[a],[a]], ['chain',{fallbackOnly:true},[],[]],
      ['hoc',{entryKey:'first'},[a,b],[a,b]], ['hoc',{entryKey:'none'},[],[]]
    ]) {
      spec={kind,scope:'session',inline:kind==='list'};winners=available;entries=registered;version++;
      const refOpts={...opts,fallback:React.createElement('i',null,'fallback'),children:React.createElement('i',null,'fallback')};
      act(()=>original.render(reference(host,slotKey,owner,refOpts,scope,spec,'owner-module')));
      const slot={slotKey,ownerProps:owner,opts,declaredInline:false,moduleName:'owner-module'};
      if (!view) view=mountComponent(ChildOutlet,target,{host,slot,scopeKey:scope.key,fallback,children:fallback});
      else {
        view.update({slot});
        flushSync(()=>{for (const notify of listeners) notify();});
      }
      expect(treeOf(target.firstElementChild),kind).toEqual(treeOf(source.firstElementChild));
    }
  } finally {
    if (view) await view.destroy();
    act(()=>original.unmount()); source.remove(); target.remove();
  }
});

it('binds renderer shares once per registration and enforces the original ownership and scope errors', () => {
  let live=true;
  const host={isLive:()=>live,specOf:()=>({kind:'keyed',scope:'session'})};
  const entry={module:'example',children:{cell:{kind:'keyed'},chain:{kind:'chain',inline:true}}};
  const render=boundRenderSlot(host,entry), chain=boundRenderSlotChain(host,entry);
  expect(boundRenderSlot(host,entry)).toBe(render);
  expect(()=>render('absent',{})).toThrow(/not declared/);
  expect(()=>render('chain',{})).toThrow(/use renderSlotChain/);
  expect(()=>chain('cell',{})).toThrow(/use renderSlot/);
  expect(chain('chain',{}).declaredInline).toBe(true);
  expect(()=>selectSlot(host,render('cell',{}),{})).toThrow(/without a scope binding/);
  live=false;
  expect(()=>render('cell',{})).toThrow(/disposed registration/);
});

it('attributes ordinary entry and factory errors once while propagating assembly errors',async()=>{
  const {reportFactoryFailure}=await import('../../app/src/factory-outlet.js');
  const {reportSlotError}=await import('../../app/src/slot-dispatch.js');
  const {SlotAssemblyError}=await import('../../app/src/ported/packages/client/ui-renderer/src/client/errors.ts');
  for(const report of [reportSlotError,reportFactoryFailure]){
    const seen=[],failure=new Error('component'),assembly=new SlotAssemblyError('configuration');
    report('owner',error=>seen.push(error),failure);
    expect(seen).toEqual([failure]);
    expect(()=>report('owner',error=>seen.push(error),assembly)).toThrow(assembly);
    expect(seen).toEqual([failure]);
  }
});

it('preserves factory session adoption, declared locals, recursion and caller prop ownership',async()=>{
  const {trackIncarnation,chooseFactoryLocal,factoryProps,factoryPlan}=await import('../../app/src/factory-outlet.js');
  const advance=trackIncarnation(),absent={key:undefined},a={key:'same',ctx:{}},b={key:'same',ctx:{}};
  expect([absent,a,a,b,absent,b].map(advance)).toEqual([0,0,0,1,2,2]);
  const fallback=()=>{},override=()=>{},definition={name:'test',scope:'root',slots:{label:{scope:'root'}}};
  let live=true;
  const host={isFactoryLive:()=>live,factoryOf:()=>definition};
  const occurrence={host,definition,selected:{label:override}};
  expect(chooseFactoryLocal(occurrence,'label',fallback).Selected).toBe(override);
  expect(chooseFactoryLocal({...occurrence,selected:{}},'label',fallback).usesFallback).toBe(true);
  expect(()=>factoryPlan(host,'test',new Set(['test']),{},absent,0,0)).toThrow(/recursive/);
  expect(()=>factoryPlan(host,'test',new Set(),{other:override},absent,0,0)).toThrow(/not declared/);
  expect(()=>factoryProps(definition,{actions:{}},{},{actions:{}},()=>{})).toThrow(/duplicate prop/);
  live=false;
  expect(()=>chooseFactoryLocal(occurrence,'label',fallback)).toThrow(/disposed/);
});


it.runIf(process.platform==='win32')('slot content preserves nested iterable order, bigint text and settled promise updates',async()=>{
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const reference=document.createElement('div'),converted=document.createElement('div');
  document.body.append(reference,converted);
  const react=createRoot(reference),svelte=mountComponent(SlotContent,converted,{value:null});
  const text=()=>expect(converted.textContent).toBe(reference.textContent);
  try {
    for(const value of [new Set([42n,'a',false]),['top',[null,true,8]],null]){
      await act(()=>react.render(value));
      svelte.update({value});text();
    }
    let settle;
    const pending=new Promise(resolve=>{settle=resolve});
    await act(()=>react.render(React.createElement(React.Suspense,{fallback:null},pending)));
    svelte.update({value:pending});text();
    await act(async()=>{settle(['done',17n]);await pending;});
    await Promise.resolve();flushSync();text();
  }finally{
    await act(()=>react.unmount());await svelte.destroy();
    reference.remove();converted.remove();
  }
});
