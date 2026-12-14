import React, {act} from 'react';
import {createRoot} from 'react-dom/client';
import {tick} from 'svelte';
import {expect, it} from 'vitest';
import {TrajectoryCell as Original, formatElapsedSeconds as originalDuration} from '../../../upstream/adapters/packages/client/ui-trajectory/src/client/TrajectoryCell.tsx';
import {mountComponent} from '../../../tools/ui-test/mount.svelte.js';
import {en,zh} from '../client-modules/packages/client/ui-trajectory/src/client/locales.js';
import Ledger from '../transcript-feedback/TrajectoryLedger.svelte';
import RequestInspection from '../transcript-feedback/RequestInspection.svelte';
import {TrajectoryCell, formatElapsedSeconds} from './index.js';

const translate = words => (key,params) => words[key].replace(/\{(\w+)\}/g,(_,name) => String(params[name]));
function shape(element) {
  return [element.tagName, Object.fromEntries([...element.attributes].map(a => [a.name,a.value])),
    element.childElementCount ? [...element.children].map(shape) : element.textContent];
}
it.runIf(process.platform === 'win32')('updates all seven kinds, selection, metrics and forwarded div props beside the original', async () => {
  const a = document.body.appendChild(document.createElement('div'));
  const b = document.body.appendChild(document.createElement('div'));
  const previous = globalThis.IS_REACT_ACT_ENVIRONMENT;
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const react = createRoot(a);
  const calls = [[],[]];
  const refs = calls.map(log => element => {log.push(['attach',element.tagName]);return () => log.push(['detach']);});
  let view;
  try {
    for (const [i,kind] of ['message','subtool','compacted','system','tool','context','user','message'].entries()) {
      const t = translate(i % 2 ? zh : en), timeSeconds = [235.2,0,null,NaN,5,0.029,1.5,123.6][i];
      const props = side => ({t, index:i+1, kind, text:'cell ' + i, timeSeconds, selected:i % 2 === 0,
        className:'owner', input:i === 0 ? 136 : undefined, output:i === 0 ? 381 : 0, think:i === 0 ? 155 : undefined,
        recordId:'record' + i, opensTurn:true, cacheRead:0, inputDetail:'private', resultSeq:77,
        'data-extra':String(i),'aria-label':'record ' + i, tabIndex:0, ref:refs[side],
        onClick:e => calls[side].push(['click',i,e.currentTarget.tagName])});
      act(() => react.render(React.createElement(Original,props(0))));
      if (view) view.update(props(1)); else view = mountComponent(TrajectoryCell,b,props(1));
      expect(shape(b.firstElementChild)).toEqual(shape(a.firstElementChild));
      expect(formatElapsedSeconds(timeSeconds,t)).toBe(originalDuration(timeSeconds,t));
      a.firstElementChild.click();
      b.firstElementChild.click();
      expect(calls[1]).toEqual(calls[0]);
    }
  } finally {
    act(() => react.unmount());await view?.destroy();a.remove();b.remove();
    globalThis.IS_REACT_ACT_ENVIRONMENT = previous;
  }
  expect(calls[1]).toEqual(calls[0]);
  expect(calls[1].filter(entry => entry[0] === 'detach')).toHaveLength(1);
});

it.runIf(process.platform === 'win32')('selected message token rows follow the actual ledger record and updated usage', async () => {
  const root = document.body.appendChild(document.createElement('div'));
  const user = {kind:'user',seq:1,time:1000,content:[],source:null};
  const assistant = {kind:'assistant',seq:2,time:2000,turn:1,step:1,blocks:[{kind:'text',text:'reply'}]};
  const snapshot = usage => ({eventNodes:[user,{...assistant,usage}], requests:[],runningCalls:[],systemPrompts:[],partial:null});
  const rows = () => [...root.querySelectorAll('aside dl dt')].map(term => [term.textContent,term.nextElementSibling.textContent]);
  const select = async kind => {
    const button = root.querySelector('.ledger button[data-kind="' + kind + '"]');
    expect(button).toBeTruthy();button.click();await tick();
  };
  let view;
  try {
    view = mountComponent(Ledger,root,{language:'en',snapshot:snapshot({outputTokens:6,reasoningTokens:2})});
    await select('message');
    expect(rows()).toEqual([['Tokens','6 tok'],['Reasoning','2 tok'],['Content','4 tok']]);
    view.update({snapshot:snapshot({outputTokens:0,reasoningTokens:3})});
    expect(rows()).toEqual([['Tokens','0 tok'],['Reasoning','3 tok'],['Content','0 tok']]);
    view.update({snapshot:snapshot({reasoningTokens:0}),language:'zh'});
    expect(rows()).toEqual([[zh['usage.tokens'],'—'],[zh['usage.reasoning'],'0 tok']]);
    view.update({snapshot:snapshot(undefined)});
    expect(rows()).toEqual([[zh['usage.tokens'],'—']]);
    await select('user');
    expect(rows()).toEqual([]);
  } finally {
    await view?.destroy();root.remove();
  }
});


it.runIf(process.platform === 'win32')('the request Usage tab displays original per-request and cumulative rows across history and locale updates', async () => {
  const host = document.body.appendChild(document.createElement('div'));
  const selected = {purpose:'assistant',turn:2,step:1,startSeq:8,status:'complete',startedAt:7,completedAt:10,resultSeq:9};
  const compact = {purpose:'compaction',turn:1,startSeq:5,status:'complete',usage:{cacheWriteTokens:3}};
  const earlier = {kind:'assistant',seq:3,time:5,turn:1,step:1,blocks:[],usage:{inputTokens:2,outputTokens:1}};
  const current = {kind:'assistant',seq:9,time:10,turn:2,step:1,blocks:[],usage:{inputTokens:0,cacheReadTokens:4,outputTokens:2,reasoningTokens:3}};
  const snapshot = (request,node) => ({requests:[compact,request],eventNodes:[earlier,node]});
  let view;
  try {
    view = mountComponent(RequestInspection,host,{language:'en',selectedRequest:selected,trajectory:snapshot(selected,current),
      completeHistory:true,loading:false,onClose(){},closeLabel:'Close'});
    const dialog=document.querySelector('[role=dialog]');
    const usageTab=[...dialog.querySelectorAll('[role=tab]')].find(node=>node.textContent===en['tab.usage']);
    usageTab.click();await tick();
    const sections=()=>[...dialog.querySelectorAll('[role=tabpanel]:not([hidden]) section')];
    const rows=node=>[...node.querySelectorAll('dl div')].map(row=>[row.firstElementChild.textContent,row.lastElementChild.textContent]);
    const values=(words,entries)=>entries.map(([key,value])=>[words['usage.'+key],translate(words)('unit.tokens',{value})]);
    expect(sections().map(s=>s.querySelector('h4').textContent)).toEqual([en['usage.thisRequest'],en['usage.sessionCumulative']]);
    expect(rows(sections()[0])).toEqual(values(en,[['input',4],['cached',4],['other',0],['output',2],['reasoning',3],['content',-1]]));
    expect(rows(sections()[1])).toEqual(values(en,[['input',9],['cached',4],['cacheCreated',3],['other',2],['output',3],['reasoning',3],['content',0]]));
    const amended={...selected,usage:{outputTokens:0}};
    view.update({language:'zh',selectedRequest:amended,trajectory:snapshot(amended,current),completeHistory:false});
    expect(rows(sections()[0])).toEqual(values(zh,[['output',0]]));
    expect(sections()[1].querySelector('p').textContent).toBe(zh['usage.notReported']);
    view.update({selectedRequest:selected,trajectory:snapshot(selected,{...current,usage:{}})});
    expect(sections()[0].querySelector('dl')).toBeTruthy();
    expect(rows(sections()[0])).toEqual([]);
    view.update({trajectory:snapshot(selected,{...current,usage:undefined})});
    expect(sections()[0].querySelector('p').textContent).toBe(zh['usage.notReported']);
  } finally {await view?.destroy();host.remove();}
});


it.runIf(process.platform === 'win32')('request timing uses measured step metrics and keeps selected timestamp text when clicked',async()=>{
  const host=document.body.appendChild(document.createElement('div')), start=1_700_000_000_125;
  const request={purpose:'assistant',startSeq:1,turn:1,step:1,status:'complete',startedAt:start-50,completedAt:start+1250,resultSeq:2};
  const node={kind:'assistant',turn:1,step:1,seq:2,time:start+1250,blocks:[{kind:'text',text:'done'}],
    timing:{stepStartTime:start,firstTokenTime:start+250},usage:{outputTokens:4}};
  const snapshot=(r,n)=>({eventNodes:n?[n]:[],requests:[r],systemPrompts:[],runningCalls:[],partial:null});
  const t=translate(en),selection=window.getSelection();
  let view;
  try{
    view=mountComponent(RequestInspection,host,{language:'en',trajectory:snapshot(request,node),selectedRequest:request,
      completeHistory:true,loading:false,onClose(){},closeLabel:'Close'});
    const dialog=document.querySelector('[role=dialog]');
    const panel=()=>dialog.querySelector('[role=tabpanel]:not([hidden])');
    const values=()=>new Map([...panel().querySelectorAll('dt')].map(term=>[term.textContent,term.nextElementSibling.textContent]));
    const heading=panel().querySelector('h3 button');
    expect(heading.textContent).toBe(en['tab.timing']);
    heading.click();await tick();
    const time=panel().querySelector('dd button');
    expect(time.title).toBe(en['timing.showUnixTimestamp']);
    expect(time.textContent).toMatch(/\d{4}-\d\d-\d\d \d\d:\d\d:\d\d\.125$/);
    const range=document.createRange();range.selectNodeContents(time);selection.addRange(range);
    time.click();await tick();expect(time.title).toBe(en['timing.showUnixTimestamp']);
    selection.removeAllRanges();time.click();await tick();
    expect(time.textContent).toBe((start/1000).toFixed(3));
    expect(values().get(en['timing.totalDuration'])).toBe(t('unit.seconds',{value:'1.25'}));
    expect(values().get(en['timing.ttft'])).toBe(t('unit.milliseconds',{value:250}));
    expect(values().get(en['timing.generation'])).toBe(t('unit.seconds',{value:'1.00'}));
    expect(values().get(en['timing.throughput'])).toBe(t('unit.tokensPerSecond',{value:'4.0'}));
    view.update({trajectory:snapshot(request,{...node,timing:undefined})});
    expect(values().get(en['timing.totalDuration'])).toBe(en['timing.notRecorded']);
    view.update({trajectory:snapshot(request,node),language:'zh'});
    expect(panel().querySelector('dd button').textContent).toBe((start/1000).toFixed(3));
    const empty={...request,status:'running',completedAt:null,resultSeq:undefined};
    view.update({language:'en',trajectory:snapshot(empty),selectedRequest:empty});
    expect(values().get(en['timing.source'])).toBe(en['timing.sessionTimestampsRunning']);
    expect(values().get(en['timing.duration'])).toBe('—');
  }finally{selection?.removeAllRanges();await view?.destroy();host.remove();}
});
