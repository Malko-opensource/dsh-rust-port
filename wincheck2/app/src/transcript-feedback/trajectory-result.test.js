import {expect,it,vi} from 'vitest';
import {tick} from 'svelte';
import {mountComponent} from '../../../tools/ui-test/mount.svelte.js';
import {RemoteStream, RemoteStreamCarrierError} from '../gateway/client/index.js';
import {createSessionResultWatcher} from './trajectory-result-owner.js';
import {en} from '../client-modules/packages/client/ui-trajectory/src/client/locales.js';
import Ledger from './TrajectoryLedger.svelte';
import Transcript from '../SessionTranscript.svelte';
import {mockIPC,clearMocks} from '@tauri-apps/api/mocks';
import {Context} from '../ported/vendor/cordis/src/index.js';
import {installConnection} from '../connection/index.js';
import * as registry from '../gateway/registry/client/index.js';
import * as gateway from '../gateway/client/index.js';
import * as remotes from '../gateway/remotes/index.js';

const calls = ['first','second'].map(id => ({kind:'tool-call',callId:id,name:'read',argsRaw:'{}'}));
const snapshot = {
  eventNodes:[
    {kind:'assistant',seq:1,time:1000,turn:1,step:1,blocks:calls},
    ...calls.map((call,i) => ({kind:'tool-result',seq:41+i,time:3000+i,callId:call.callId,name:'read',callTime:2000,
      call:{name:'read',argsRaw:'{}'},content:[{type:'text',text:'rendered ' + call.callId}],isError:false,subCalls:[]})),
  ],
  systemPrompts:[],requests:[],runningCalls:[],partial:null,
};

it.runIf(process.platform === 'win32')('the Result tab opens only the selected stream and disposes replaced owners, hidden inspectors and late deliveries', async () => {
  const target = document.body.appendChild(document.createElement('div'));
  const opened = [];
  const factory = owner => (seq,publish) => {
    const row = {owner,seq,publish,closed:0};
    opened.push(row);
    return () => {row.closed++;};
  };
  let view;
  const rows = () => [...target.querySelectorAll('.ledger button[data-kind="tool"]')];
  const tab = name => [...target.querySelectorAll('aside [role=tab]')].find(button => button.textContent === name);
  const raw = () => target.querySelector('section[aria-label="Raw result"]');
  const rendered = () => target.querySelector('section[aria-label="Rendered result"]');
  async function click(button) {expect(button).toBeTruthy();button.click();await tick();}
  try {
    view = mountComponent(Ledger,target,{snapshot,language:'en',watchToolResult:factory('A')});
    await click(rows()[0]);
    expect(opened).toHaveLength(0);
    await click(tab('Result'));
    expect(opened.map(item => [item.owner,item.seq])).toEqual([['A',41]]);
    for (const value of [null,false,0,'',{answer:42}]) {
      opened[0].publish(value);await tick();
      expect(JSON.parse(raw().querySelector('pre').textContent)).toEqual(value);
      expect(rendered().textContent).toContain('rendered first');
    }
    opened[0].publish(undefined);await tick();
    expect(raw().textContent).toContain('Raw results are only available for live tool calls');
    expect(rendered().textContent).toContain('rendered first');
    await click(rows()[1]);
    expect(opened[0].closed).toBe(1);
    expect(opened[1].seq).toBe(42);
    view.update({watchToolResult:factory('B')});
    expect(opened[1].closed).toBe(1);
    expect(opened[2].owner).toBe('B');
    opened[0].publish('late first');opened[1].publish('late second');await tick();
    expect(raw().querySelector('pre')).toBeNull();
    opened[2].publish('current');await tick();
    expect(raw().querySelector('pre').textContent).toBe('"current"');
    await click(tab('Summary'));
    expect(opened[2].closed).toBe(1);
    expect(raw()).toBeNull();
    const summaryResult = [...target.querySelectorAll('aside h3 button')].find(b => b.textContent === 'Result');
    await click(summaryResult);
    view.update({inspectorVisible:false});
    expect(opened[3].closed).toBe(1);
    view.update({inspectorVisible:true});
    expect(raw()).toBeNull();
    await click(tab('Result'));
    await click(target.querySelector('.detail-heading button'));
    expect(opened[4].closed).toBe(1);
    await click(rows()[0]);
    expect(opened[5].seq).toBe(41);
  } finally {
    await view?.destroy();target.remove();
  }
  expect(opened.map(item => item.closed)).toEqual([1,1,1,1,1,1]);
});

it.runIf(process.platform === 'win32')('generated gateway watcher reports terminal errors and clears values before waiting for a reconnect or disposal', async () => {
  for (const failure of [new Error('endpoint unavailable'),new RemoteStreamCarrierError('carrier lost')]) {
    const reported=[],values=[],requests=[];
    let finished=false;
    const connection={generation:{getSnapshot:()=>undefined,subscribe:()=>()=>{}}};
    const remote = {$stream:options => new RemoteStream(connection,options),
      toolResults:{async *watch(request,signal) {
        requests.push([request,signal]);
        try { yield {available:false}; yield {available:true,value:null}; throw failure; }
        finally { finished=true; }
      }}};
    const watch=createSessionResultWatcher({remote,logger:{warn:(...args)=>reported.push(args)}},'s');
    const close=watch(41,value=>values.push(value));
    try {
      await expect.poll(()=>values.length).toBeGreaterThanOrEqual(3);
      expect(values.slice(0,3)).toEqual([undefined,null,undefined]);
      expect(requests[0][0]).toEqual({sessionId:'s',seq:41});
      if (failure instanceof RemoteStreamCarrierError) expect(reported).toEqual([]);
      else {
        expect(reported).toHaveLength(1);
        expect(reported[0][0]).toBe('live tool result unavailable: %s');
        expect(reported[0][1]).toMatchObject({code:'gateway/internal',message:failure.message,cause:failure});
      }
    } finally {close();}
    await expect.poll(()=>requests[0][1].aborted).toBe(true);
    expect(finished).toBe(true);
  }
});

it.runIf(process.platform === 'win32')('opens and releases the generated gateway method through the session’s Trajectory tab', async () => {
  const at = (seq,type,data,extra) => ({type:'event',event:{seq,time:1000+seq,type,data,...extra}});
  const coords = {turn:1,step:1};
  const records = [at(1,'turn/start',{turn:1}),at(2,'step/start',coords),
    at(3,'tool/call',{...coords,callId:'read-notes',name:'read',arguments:'{"path":"notes.txt"}'}),
    at(4,'tool/result',{...coords,message:{id:'result',role:'tool',toolCallId:'read-notes',
      source:{kind:'tool',callId:'read-notes'},content:[{type:'text',text:'stored rendering'}]}},{surfaceOp:'append'}),
    at(5,'step/end',coords),at(6,'turn/end',{turn:1,reason:{kind:'completed'}})];
  mockIPC(command => {
    if (command === 'open_session_history') return 106;
    if (command === 'close_session_history') return;
    if (command === 'session_turn_outline') return '[]';
    if (command === 'session_output_next') return 'null';
    if (command === 'session_history_page') return JSON.stringify({records,cursor:6,hasMore:false});
    throw Error(command);
  });
  const ctx = new Context(), requests=[];
  const root = document.body.appendChild(document.createElement('div'));
  let view;
  const click = name => [...root.querySelectorAll('[role=tab]')].find(tab=>tab.textContent===name).click();
  try {
    installConnection(ctx,{interactions:'answer',transport:{
      async *openStream(endpoint,payload,signal) {
        if (endpoint === '$events') yield {type:'ready',clientId:'client',host:{home:'/fixture'}};
        else if (endpoint === 'toolResults/watch') {
          requests.push({payload,signal});
          yield {available:true,value:null};
        } else throw Error(endpoint);
        if (!signal.aborted) await new Promise(done => signal.addEventListener('abort',done,{once:true}));
      },
    }});
    await ctx.plugin(registry);
    await ctx.plugin(gateway);
    await ctx.plugin(remotes);
    view = mountComponent(Transcript,root,{workspaceId:'w',sessionId:'session',language:'en',title:'Transcript',
      onClose(){},base:{close:'Close',retry:'Retry'},commandContext:ctx});
    click('Trajectory');
    const row=()=>root.querySelector('.ledger button[data-kind=tool]');
    await expect.poll(row).toBeTruthy();
    row().click();
    await tick();
    expect(requests).toHaveLength(0);
    click('Result');
    await expect.poll(()=>root.querySelector('[aria-label="Raw result"] pre')?.textContent).toBe('null');
    expect(requests.map(entry=>entry.payload)).toEqual([{args:{request:{sessionId:'session',seq:4}}}]);
    expect(root.querySelector('[aria-label="Rendered result"]').textContent).toContain('stored rendering');
    click('Chat');
    await expect.poll(()=>requests[0].signal.aborted).toBe(true);
  } finally {
    await view?.destroy();await ctx.fiber.dispose();root.remove();clearMocks();
  }
});


it.runIf(process.platform === 'win32')('program overview copies exact output with timed status and disposes feedback on tab change', async () => {
  const target=document.body.appendChild(document.createElement('div'));
  const prior=Object.getOwnPropertyDescriptor(navigator,'clipboard'),exec=Object.getOwnPropertyDescriptor(document,'execCommand');
  const writeText=vi.fn(async()=>{}),copyFallback=vi.fn(()=>false);
  const argsRaw=JSON.stringify({code:'return 1'});
  const events=snapshot.eventNodes;
  const text='first line\n  second line  ';
  const scene={...snapshot,eventNodes:[
    {...events[0],blocks:[{...calls[0],name:'run_code',argsRaw},calls[1]]},
    {...events[1],name:'run_code',call:{name:'run_code',argsRaw},content:[{type:'text',text}]},events[2],
  ]};
  Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText}});
  Object.defineProperty(document,'execCommand',{configurable:true,value:copyFallback});
  let view;
  try{
    view=mountComponent(Ledger,target,{snapshot:scene,language:'en'});
    const tools=target.querySelectorAll('.ledger button[data-kind="tool"]');
    tools[0].click();await tick();
    const button=target.querySelector('aside button[aria-label="'+en['code.copyOutput']+'"]');
    expect(button?.getAttribute('data-state')).toBe('idle');
    vi.useFakeTimers();
    button.click();await vi.advanceTimersByTimeAsync(0);
    expect(writeText).toHaveBeenCalledWith(text);
    expect(button.getAttribute('aria-label')).toBe(en.copied);
    await vi.advanceTimersByTimeAsync(1000);button.click();await vi.advanceTimersByTimeAsync(0);
    await vi.advanceTimersByTimeAsync(499);expect(button.dataset.state).toBe('copied');
    await vi.advanceTimersByTimeAsync(1);expect(button.dataset.state).toBe('idle');
    writeText.mockRejectedValueOnce(new Error('unavailable'));
    button.click();await vi.advanceTimersByTimeAsync(0);
    expect(button.getAttribute('aria-label')).toBe(en['copy.failed']);
    expect(copyFallback).toHaveBeenCalledWith('copy');
    const clear=vi.spyOn(globalThis,'clearTimeout');
    const tab=[...target.querySelectorAll('aside [role=tab]')].find(x=>x.textContent===en['tab.result']);
    tab.click();await tick();
    expect(button.isConnected).toBe(false);
    expect(clear).toHaveBeenCalled();clear.mockRestore();
    expect(target.querySelector('aside button[data-state]')).toBeNull();
    const summary=[...target.querySelectorAll('aside [role=tab]')].find(x=>x.textContent===en['tab.summary']);
    summary.click();await tick();
    expect(target.querySelector('aside button[data-state=idle]')).toBeTruthy();
    tools[1].click();await tick();
    expect(target.querySelector('aside button[data-state]')).toBeNull();
  }finally{
    await view?.destroy();target.remove();vi.restoreAllMocks();vi.useRealTimers();
    if(prior)Object.defineProperty(navigator,'clipboard',prior);else delete navigator.clipboard;
    if(exec)Object.defineProperty(document,'execCommand',exec);else delete document.execCommand;
  }
});
