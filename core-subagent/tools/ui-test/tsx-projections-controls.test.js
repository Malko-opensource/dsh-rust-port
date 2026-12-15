import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {it,expect,vi} from 'vitest';
import {mountComponent} from './mount.svelte.js';
import {projectionCases} from './generated-projection-cases.mjs';
import * as publicControls from '../../app/src/ported/packages/client/ui-primitives/src/client/index.ts';

// Drive the same native observer inputs through the original and ported public
// functions. Recorded targets use identity, not pixels from jsdom's layout.
it.runIf(process.platform==='win32')('the public menu group keeps its accessible heading and retires resized and disposed native observers',async()=>{
  const pair=projectionCases.find(p=>p.path.endsWith('/ui-primitives/src/client/MenuGroup.tsx'));
  expect(pair).toBeDefined();
  expect(publicControls.MenuGroup).toBe(pair.converted.MenuGroup);
  expect(publicControls.observeStickyMenuGroups).toBe(pair.converted.observeStickyMenuGroups);
  const previous=globalThis.IS_REACT_ACT_ENVIRONMENT;
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  async function run(module,react){
    const viewport=document.createElement('div'),io=[],ro=[];
    const stub=records=>class{
      targets=[];disconnects=0;
      constructor(callback,options){this.notify=entry=>callback([entry],this);this.options=options;records.push(this);}
      observe(target){this.targets.push(target);}
      disconnect(){this.disconnects++;}
    };
    vi.stubGlobal('IntersectionObserver',stub(io));vi.stubGlobal('ResizeObserver',stub(ro));
    const props={label:'작업',children:'선택'};
    const root=react&&createRoot(viewport);
    let mounted,dispose;
    try{
      if(react)await act(()=>root.render(React.createElement(module.MenuGroup,props)));
      else mounted=mountComponent(module.MenuGroup,viewport,props);
      const section=viewport.querySelector('[role="group"]');
      const heading=section.querySelector('[data-menu-group-heading]'),start=section.querySelector('[data-menu-group-start]');
      expect(heading.id).not.toBe('');
      expect(section.getAttribute('aria-labelledby')).toBe(heading.id);
      expect(start.getAttribute('aria-hidden')).toBe('true');
      expect(section.textContent).toBe('작업선택');
      const update={label:'변경',children:0};
      if(react)await act(()=>root.render(React.createElement(module.MenuGroup,update)));
      else mounted.update(update);
      expect(section.querySelector('[data-menu-group-heading]')).toBe(heading);
      expect(section.textContent).toBe('변경0');
      dispose=module.observeStickyMenuGroups(viewport);
      expect(io).toHaveLength(1);expect(io[0].targets).toEqual([start]);expect(ro[0].targets).toEqual([viewport]);
      const size=h=>ro[0].notify({target:viewport,contentRect:{height:h}});
      const sample=(observer,target,top,time)=>observer.notify({target,time,boundingClientRect:{top,bottom:20},rootBounds:{top:0},isIntersecting:true});
      const stuck=()=>heading.hasAttribute('data-stuck'),states=[stuck()];
      size(100);size(100);
      expect(io).toHaveLength(2);expect(io[1].targets).toEqual([section]);
      sample(io[1],section,-2,4);states.push(stuck());
      sample(io[0],start,3,3);states.push(stuck());
      size(150);
      expect(io[1].disconnects).toBe(1);
      sample(io[1],section,2,5);states.push(stuck());
      sample(io[2],section,2,6);states.push(stuck());
      sample(io[2],section,-2,7);states.push(stuck());
      dispose();dispose();states.push(stuck());
      sample(io[2],section,-2,8);size(160);states.push(stuck());
      expect(io).toHaveLength(3);
      expect(io.map(o=>o.disconnects)).toEqual([1,1,1]);expect(ro[0].disconnects).toBe(1);
      return {states,margins:io.slice(1).map(o=>o.options.rootMargin)};
    }finally{
      dispose?.();
      if(react)await act(()=>root.unmount());else if(mounted)await mounted.destroy();
      vi.unstubAllGlobals();
    }
  }
  try{
    const source=await run(pair.original,true);
    expect(source.states).toEqual([false,true,true,true,false,true,false,false]);
    expect(await run(publicControls,false)).toEqual(source);
  }finally{globalThis.IS_REACT_ACT_ENVIRONMENT=previous;}
});

it.runIf(process.platform==='win32')('the turn renders nested localized column labels and new owner props without replacing keyed columns',async()=>{
  const {LocaleRuntime}=await import('../../app/src/product-locale.js');
  const {entryBindings}=await import('../../app/src/slot-bindings.js');
  const {NS,en,zh}=await import('../../app/src/client-modules/packages/client/ui-trajectory/src/client/locales.js');
  const locale=new LocaleRuntime({emit(){}},undefined,{languages:['en']});
  const release=locale.register(NS,{en,zh});
  const binding={props:{},hooks:{},keyedHooks:{}};
  const host={root:{getSnapshot:()=>binding,subscribe:()=>()=>{}},storeOf:()=>undefined,locale};
  const pair=projectionCases.find(p=>p.path.endsWith('/ui-trajectory/src/client/TrajectoryTurn.tsx'));
  const previous=globalThis.IS_REACT_ACT_ENVIRONMENT;
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const reference=document.createElement('main'),target=document.createElement('main');
  const root=createRoot(reference);
  let mounted,nodes;
  try{
    for(const [language,turn,children] of [['en',1,'first'],['zh',3,0],['en',4,'']]){
      locale.setLocale(language);
      const t=entryBindings(host,{locale:NS},{scope:'root'}).props.t;
      const props={turn,children,t};
      await act(()=>root.render(React.createElement(pair.original.TrajectoryTurn,props)));
      if(!mounted)mounted=mountComponent(pair.converted.TrajectoryTurn,target,props);else mounted.update(props);
      const sets=[reference,target].map(container=>{
        const section=container.querySelector('section');
        expect(section.getAttribute('data-turn')).toBe(String(turn));
        const labels=[...section.querySelectorAll('[aria-hidden="true"] > span')];
        expect(labels.map(node=>node.textContent)).toEqual(['column.input','column.output','column.think','column.time'].map(k=>t(k)));
        expect(section.querySelector('span').textContent).toBe(t('turn.label',{turn}));
        expect(section.lastElementChild.textContent).toBe(String(children));
        return labels;
      });
      expect(target.textContent).toBe(reference.textContent);
      if(nodes)sets.forEach((arr,i)=>arr.forEach((label,j)=>expect(label).toBe(nodes[i][j])));
      nodes=sets;
    }
  }finally{
    await act(()=>root.unmount());if(mounted)await mounted.destroy();
    release();globalThis.IS_REACT_ACT_ENVIRONMENT=previous;
  }
});
