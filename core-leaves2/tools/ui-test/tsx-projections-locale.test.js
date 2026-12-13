import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {it,expect} from 'vitest';
import {entryBindings} from '../../app/src/slot-bindings.js';
import {LocaleRuntime} from '../../app/src/product-locale.js';
import {NS,en,zh} from '../../app/src/ported/packages/client/ui-subagent/src/client/locales.ts';
import {SubagentReadOnlyComposer as Original} from '../../upstream/tsx-projections/packages/client/ui-subagent/src/client/SubagentReadOnlyComposer.tsx';
import Converted from '../../app/src/projected-ui/packages/client/ui-subagent/src/client/SubagentReadOnlyComposer/SubagentReadOnlyComposer.svelte';
import {mountComponent} from './mount.svelte.js';

it.runIf(process.platform==='win32')('the registered locale seat refreshes the original and projected read-only composer on language and dictionary changes',async()=>{
  const previous=globalThis.IS_REACT_ACT_ENVIRONMENT;
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const locale=new LocaleRuntime({emit(){}},undefined,{languages:['en']});
  const binding={props:{},hooks:{},keyedHooks:{}};
  const host={root:{getSnapshot:()=>binding,subscribe:()=>()=>{}},storeOf:()=>undefined,locale};
  const entry={locale:NS},spec={scope:'root'};
  const translate=()=>entryBindings(host,entry,spec).props.t;
  const release=locale.register(NS,{en,zh});
  const source=document.createElement('main'),target=document.createElement('main'),root=createRoot(source);
  let view;
  async function update(reason,dictionary){
    const props={matched:{reason},t:translate()};
    await act(()=>root.render(React.createElement(Original,props)));
    if(view)view.update(props);
    else view=mountComponent(Converted,target,props);
    const prefix=reason==='one-shot'?'readonly.oneShot.':'readonly.';
    const key=prefix+(reason==='one-shot'?'body':'unknown.body');
    for(const element of [source,target]){
      const status=element.querySelector('[role="status"]');
      expect(status.querySelector('strong').textContent).toBe(dictionary?.[prefix+'title']??prefix+'title');
      expect(status.querySelector('span').textContent).toBe(dictionary?.[key]??key);
    }
    expect(target.firstElementChild.className).toBe(source.firstElementChild.className);
  }
  try{
    await update('one-shot',en);
    const originalNode=source.firstElementChild,convertedNode=target.firstElementChild,old=translate();
    await update('unknown',en);
    expect(translate()).toBe(old);
    locale.setLocale('zh');
    expect(translate()).not.toBe(old);
    await update('unknown',zh);
    release();
    await update('one-shot');
    expect(source.firstElementChild).toBe(originalNode);
    expect(target.firstElementChild).toBe(convertedNode);
  }finally{
    await act(()=>root.unmount());
    if(view)await view.destroy();
    globalThis.IS_REACT_ACT_ENVIRONMENT=previous;
  }
});
