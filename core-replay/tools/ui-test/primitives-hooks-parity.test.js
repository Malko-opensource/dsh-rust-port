// Hook parity: the original React hooks (useDismissOnOutsidePointer, useModalLayer, useRowDragPreview,
// useAnchoredMaxHeight, useCodeHighlighter) and their Svelte forms in app/src/primitives drive the same probe DOM;
// callback logs, focus and preview nodes are compared after the same events.
// Run: npm run test:ui -- tools/ui-test/primitives-hooks-parity.test.js (code highlighting needs
// tools/ui-test/primitives-parity.config.mjs; under the shared config that part is skipped).
import {ORIGINAL_ROOT} from '../sibling-repos.mjs';
import {afterEach,beforeAll,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {mountComponent} from './mount.svelte.js';
import Probe from './primitives-hooks-probe.svelte';

const base='../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/';
const originals=import.meta.glob('../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/{useDismissOnOutsidePointer,useModalLayer,useRowDragPreview,useAnchoredMaxHeight,code-highlighting,markdown/highlight}.ts');
const PACKAGE=ORIGINAL_ROOT+'/packages/client/ui-primitives/';
let React,act,createRoot,hooks={},originalHighlight;
beforeAll(async()=>{
  React=(await import(/* @vite-ignore */PACKAGE+'node_modules/react/index.js')).default;
  act=React.act;
  ({createRoot}=await import(/* @vite-ignore */PACKAGE+'node_modules/react-dom/client.js'));
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  for(const name of ['useDismissOnOutsidePointer','useModalLayer','useRowDragPreview','useAnchoredMaxHeight']) Object.assign(hooks,await originals[base+name+'.ts']());
  // code-highlighting.ts imports @deepseek-ai/dsh-util-code-language, which only
  // tools/ui-test/primitives-parity.config.mjs resolves (to its source). Under that config a load failure fails the
  // suite; under the shared config the highlighter comparison is skipped.
  if(process.env.PRIMITIVES_PARITY_SOURCES) {
    const highlighting=await originals[base+'code-highlighting.ts']();
    if(typeof highlighting.useCodeHighlighter!=='function') throw Error('the original code-highlighting.ts has no useCodeHighlighter export');
    Object.assign(hooks,highlighting);
    originalHighlight=await originals[base+'markdown/highlight.ts']();
  }
},60000);
afterEach(()=>{document.body.replaceChildren();});

function ReactProbe({open,onDismiss,record,language,expose}) {
  const h=React.createElement, ref=()=>React.useRef(null);
  const root=ref(), dialog=ref(), row=ref(), overlay=ref(), portal=ref();
  hooks.useDismissOnOutsidePointer(root,open,onDismiss,portal);
  hooks.useModalLayer(dialog,open,()=>record('modal-close'));
  const preview=hooks.useRowDragPreview('previewClass');
  const maxHeight=hooks.useAnchoredMaxHeight(overlay,300,open);
  const highlight=hooks.useCodeHighlighter?.(language);
  expose({preview,row:()=>row.current,highlight,maxHeight:()=>maxHeight});
  return h(React.Fragment,null,
    h('div',{ref:root},h('button',null,'inside')),
    open&&h('div',{ref:dialog,role:'dialog','aria-modal':'true'},h('button',null,'first'),h('button',null,'last')),
    h('div',{ref:row,'data-row-key':'r1'},h('button',null,'row')),
    h('div',{ref:overlay},'overlay'),
    h('div',{ref:portal,'data-portal':''},h('button',null,'in portal')));
}

async function scenario(framework) {
  const target=document.createElement('div');
  const outside=document.createElement('button');
  outside.textContent='outside';
  document.body.append(outside,target);
  outside.focus();
  const log=[];
  let api;
  const props={open:true,onDismiss:value=>log.push('dismiss A:'+value),record:entry=>log.push(entry),language:'ts',expose:value=>{api=value;}};
  let update,destroy;
  const dispatch=fn=>framework==='react'?act(fn):flushSync(fn);
  if(framework==='react') {
    const root=createRoot(target);
    let current=props;
    update=next=>{current={...current,...next};act(()=>root.render(React.createElement(ReactProbe,current)));};
    destroy=()=>act(()=>root.unmount());
    update({});
  } else {
    const app=mountComponent(Probe,target,props);
    update=app.update; destroy=app.destroy;
  }
  const out={};
  out.focusOnOpen=document.activeElement?.textContent;
  const press=node=>dispatch(()=>node.dispatchEvent(new MouseEvent('pointerdown',{bubbles:true})));
  press(target.querySelector('div button'));
  press(target.querySelector('[data-portal] button'));
  press(outside);
  // The owner replaces its dismiss handler while the surface stays open: the next outside press calls the new one.
  update({onDismiss:value=>log.push('dismiss B:'+value)});
  press(outside);
  dispatch(()=>document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true,cancelable:true})));
  out.focusAfterTab=document.activeElement?.textContent;
  dispatch(()=>document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true})));
  out.maxHeight=api.maxHeight();
  const images=[];
  const event={currentTarget:api.row(),clientX:3,clientY:4,dataTransfer:{setDragImage:(image,x,y)=>images.push([image.className.replace(/_([\w]+)_[0-9a-f]{6}/g,'$1'),x,y])}};
  api.preview.start(event);
  out.preview=[...document.body.querySelectorAll('[aria-hidden="true"][inert], div[aria-hidden="true"]')].map(node=>node.outerHTML.replace(/_([\w]+)_[0-9a-f]{6}/g,'$1'));
  out.images=images;
  out.cleared=[api.preview.clear(),api.preview.clear()];
  update({open:false});
  out.focusAfterClose=document.activeElement?.textContent;
  dispatch(()=>outside.dispatchEvent(new MouseEvent('pointerdown',{bubbles:true})));
  out.highlight=hooks.useCodeHighlighter===undefined?'skipped':JSON.stringify(api.highlight('const a: number = 1'));
  out.log=[...log];
  if(framework==='react') destroy(); else await destroy();
  return out;
}

it('hooks drive the same DOM effects as the original React hooks',async()=>{
  const expected=await scenario('react');
  document.body.replaceChildren();
  const actual=await scenario('svelte');
  if(hooks.useCodeHighlighter===undefined) actual.highlight='skipped';
  else {
    // Real token spans, not a loading fallback: the TypeScript grammar is built in, and the original's own
    // highlightLines must agree with what the React hook returned.
    expect(JSON.parse(expected.highlight)?.[0]?.length).toBeGreaterThan(1);
    expect(expected.highlight).toEqual(JSON.stringify(originalHighlight.highlightLines('const a: number = 1','ts')));
  }
  expect(expected.log).toContain('dismiss B:false');
  if(process.env.PARITY_DEBUG) console.log(JSON.stringify(expected));
  expect(actual).toEqual(expected);
},60000);
