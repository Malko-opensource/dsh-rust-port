// Parity: original ui-reference components (React) vs the Svelte port in app/src/reference.
// Replays the cases of the original's file-reference.client.spec.tsx (4), which renders React through
// @testing-library and therefore cannot run against the port in place: each case runs on both frameworks with the
// same props and steps; normalized DOM (the portaled failure dialog included) and the recorded calls must be equal
// after every step, and the spec's own assertions are checked on the port. A React rerender with another component
// (FileReference -> FolderReference) is a separate run of each component.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {both} from './experimental-ui-kit.js';
import {stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {allByRole,byRole,byText,clickOn,run,sameRecords} from './permission-presets-kit.js';
import {FileReference as OriginalFile,FolderReference as OriginalFolder} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-reference/src/client/FileReference.tsx';
import {contextMenuHook} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/context-menu.ts';
import {createContextMenuBindings} from '../../../app/src/client-modules/packages/client/ui-context-menu/src/client/trigger.js';
import {en} from '../../../app/src/client-modules/packages/client/ui-reference/src/client/locales.js';
import FileReference from '../../../app/src/reference/FileReference.svelte';
import FolderReference from '../../../app/src/reference/FolderReference.svelte';

beforeEach(()=>{stubBrowserApis(vi);});
afterEach(()=>{document.body.replaceChildren();vi.unstubAllGlobals();});
const same=records=>sameRecords(expect,records);
const t=(key,params)=>{
  const template=en[key] ?? key;
  return params ? template.replace(/\{(\w+)\}/g,(m,name)=>name in params?String(params[name]):m) : template;
};
/** useContextMenu per framework: the original test hook for React, the product bindings (native events) for Svelte. */
const menuHook=(framework,open=()=>{throw new Error('Unexpected context menu');})=>framework==='react'
  ? contextMenuHook(open) : (bindings=>()=>bindings)(createContextMenuBindings(open,()=>true));
const presenceHook=presence=>path=>presence[path];
const PRESENT=presenceHook({'docs/a b.md':'present','docs/':'present'});
const FOLDER={id:'folder',start:0,end:6,data:{path:'docs/',label:'docs'}};
/** The spec's props(); `openFile` answers from `behaviour(call index)` and logs its path. */
function props({usePathPresence=PRESENT,behaviour=()=>{},extra={}}={}) {
  return (framework,log)=>{
    let calls=0;
    return {
      node:{id:'file',start:0,end:14,data:{path:'docs/a b.md',label:'a b.md'}},
      raw:'@"docs/a b.md"',interactive:true,usePathPresence,t,
      openFile:path=>{log.push(['openFile',path]);behaviour(calls++);},
      useContextMenu:menuHook(framework),sessionId:'original',resolveFilePath:path=>`/workspace/${path}`,
      ...(typeof extra==='function'?extra(log,framework):extra),
    };
  };
}

it('FileReference keeps the original spelling until the Host confirms the path exists',async()=>{
  for(const presence of [undefined,'absent']) {
    const usePathPresence=presenceHook({'docs/a b.md':presence,'docs/':presence});
    const seen=[];
    const file=same(await both(OriginalFile,FileReference,props({usePathPresence}),[
      ['text',async({target})=>{seen.push(target.textContent,target.querySelector('[data-ref-chip]'));}]]));
    same(await both(OriginalFolder,FolderReference,props({usePathPresence,extra:{node:FOLDER,raw:'@docs/'}}),[
      ['text',async({target})=>{seen.push(target.textContent,target.querySelector('[data-ref-chip]'));}]]));
    expect(seen).toEqual(['@"docs/a b.md"',null,'@"docs/a b.md"',null,'@docs/',null,'@docs/',null]);
    expect(file[1].at(-1).log).toEqual([]);
  }
});

it('FileReference opens the decoded path and leaves summaries and folders non-interactive',async()=>{
  const seen=[];
  const [,actual]=same(await both(OriginalFile,FileReference,props(),[
    ['open',clickOn(()=>byRole('button','a b.md'))],
    ['no dialog',run(()=>{seen.push(allByRole('dialog').length);})],
    ['summary',async({update,dispatch})=>{dispatch(()=>update({interactive:false}));}],
    ['inert',run(()=>{seen.push(byText('a b.md').getAttribute('title'),allByRole('button').length);})],
  ]));
  expect(actual.at(-1).log).toEqual([['openFile','docs/a b.md']]);
  same(await both(OriginalFolder,FolderReference,props({extra:{node:FOLDER,raw:'@docs/'}}),[
    ['inert',run(()=>{seen.push(byText('docs').getAttribute('title'),allByRole('button').length);})],
  ]));
  expect(seen).toEqual([0,'@"docs/a b.md"',0,0,'@"docs/a b.md"',0,'@docs/',0,'@docs/',0]);
});

it('FileReference keeps a navigation failure local and retries or closes without losing the reference',async()=>{
  const outcomes=[true,true,false,true];
  const seen=[];
  const [,actual]=same(await both(OriginalFile,FileReference,props({behaviour:call=>{if(outcomes[call]) throw new Error('unavailable');}}),[
    ['open',clickOn(()=>byRole('button','a b.md'))],
    ['dialog',run(()=>{seen.push(byRole('dialog','Couldn’t open file').textContent.includes('Couldn’t open “docs/a b.md”'));})],
    ['retry',clickOn(()=>byRole('button','Retry'))],['still',run(()=>{seen.push(allByRole('dialog').length);})],
    ['retry again',clickOn(()=>byRole('button','Retry'))],['gone',run(()=>{seen.push(allByRole('dialog').length);})],
    ['open again',clickOn(()=>byRole('button','a b.md'))],
    ['close',clickOn(()=>allByRole('button','Close').at(-1))],
    ['closed',run(()=>{seen.push(allByRole('dialog').length,allByRole('button','a b.md').length);})],
  ]));
  expect(seen.slice(seen.length/2)).toEqual([true,1,0,0,1]);
  expect(actual.at(-1).log.map(([,path])=>path)).toEqual(['docs/a b.md','docs/a b.md','docs/a b.md','docs/a b.md']);
});

it('FileReference declares workspace-relative targets for pointer and keyboard gestures and leaves previews inert',async()=>{
  const roots={};
  const extra=(log,framework)=>({
    useContextMenu:menuHook(framework,(target,point)=>{log.push(['menu',target,point]);}),
    resolveFilePath:path=>{log.push(['resolve',path]);return `${roots.current}/${path}`;},
  });
  const seen=[];
  roots.current='/first';
  const [,actual]=same(await both(OriginalFile,FileReference,props({extra}),[
    ['root',async()=>{roots.current='/workspace';}],
    ['gestures',run(()=>{
      const chip=byRole('button','a b.md');
      chip.getBoundingClientRect=()=>new DOMRect(20,30,100,20);
      chip.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:40,clientY:50}));
      chip.dispatchEvent(new KeyboardEvent('keydown',{bubbles:true,cancelable:true,key:'F10',shiftKey:true}));
      seen.push(document.activeElement===chip);
    })],
    ['summary',async({update,dispatch})=>{dispatch(()=>update({interactive:false}));}],
    ['inert',run(()=>{
      const label=byText('a b.md');
      seen.push(label.dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true})));
    })],
  ]));
  expect(seen.slice(seen.length/2)).toEqual([true,true]);
  expect(actual.at(-1).log.filter(([kind])=>kind==='menu')).toEqual([
    ['menu',{kind:'file',value:{sessionId:'original',path:'/workspace/docs/a b.md'}},{x:40,y:50}],
    ['menu',{kind:'file',value:{sessionId:'original',path:'/workspace/docs/a b.md'}},{x:20,y:50}],
  ]);
  // resolveFilePath runs only when a gesture asks for the target (never at render).
  expect(actual.at(-1).log.filter(([kind])=>kind==='resolve')).toEqual([['resolve','docs/a b.md'],['resolve','docs/a b.md']]);
  roots.current='/first';
});
