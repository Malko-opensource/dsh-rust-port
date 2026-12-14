import {expect,it,vi} from 'vitest';
import {tick} from 'svelte';
import {Context} from '../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import * as client from '../../app/src/statistics/index.js';
import StatsView from '../../app/src/statistics/StatsView.svelte';
import {createStatisticsAssembler} from '../../app/src/statistics/history.js';
import {EMPTY_STATS_SNAPSHOT} from '../../app/src/statistics/stats-snapshot-builder.js';
import {en} from '../../app/src/client-modules/packages/experimental/client-ui-stats/src/client/locales.js';
import {bindSnapshotSelector} from '../../app/src/sidebar-snapshot.js';
import {mountComponent} from './mount.svelte.js';

const windows=it.runIf(process.platform==='win32');
const t=(key,params={})=>en[key].replace(/\{([^}]+)\}/g,(_,k)=>String(params[k]));
const event=(seq,type,data,time)=>({type:'event',event:{seq,time,type,data}});
windows('projects durable tool results, registers the session view, copies the selected payload and retires pending paging',async()=>{
  const ctx=new Context(), root=document.body.appendChild(document.createElement('div'));
  const slots=ctx.plugin(SlotRegistry);await slots.await();
  ctx.slots.register({name:'root',children:{'conversation.view':{kind:'list',scope:'session'}}},()=>null);
  const assembler=createStatisticsAssembler(ctx);
  const entries=[
    event(1,'turn/start',{turn:1},1000),
    event(2,'user/message',{role:'user',id:'u1',source:{kind:'user'},content:[{type:'text',text:'Read file'}]},1100),
    event(3,'step/start',{turn:1,step:1},2000),
    event(4,'tool/call',{turn:1,step:1,callId:'c',name:'read',arguments:'{"file_path":"/a/b/c.ts"}'},2500),
    event(5,'tool/result',{turn:1,step:1,message:{role:'tool',content:[{type:'text',text:'one\ntwo'}],source:{callId:'c'}}},2700),
    event(6,'step/end',{turn:1,step:1},2800),event(7,'turn/end',{turn:1,reason:{kind:'completed'}},2800),
  ];
  assembler.replaceWindow(entries.slice(0,5),false);
  assembler.activateTarget('stats');for(const entry of entries.slice(5)) assembler.append(entry);assembler.flush();
  const snapshot=assembler.snapshot('stats');
  expect(snapshot).toMatchObject({stepCount:1,turns:[{prompt:'Read file',steps:[{startTime:2000,toolOutput:7}]}]});
  const target={subscribe:()=>()=>{},getSnapshot:()=>snapshot};
  const binding={session:{subscribe:vi.fn(()=>()=>{}),getSnapshot:()=>({openState:'cold'}),loadOlder:vi.fn()}};
  const definitions=[],views=[];
  ctx.provide('sessions',{binding:()=>binding});
  ctx.provide('locale',{register:()=>()=>{},bind:()=>t});
  ctx.provide('uiConversation',{binding:()=>({target:()=>target}),events:{register:d=>definitions.push(d)},views:{register:v=>views.push(v)}});
  const fiber=ctx.plugin({inject:client.inject,apply:client.apply});await fiber.await();
  const existing=Object.getOwnPropertyDescriptor(navigator,'clipboard'), clipboard={writeText:vi.fn(async()=>{})};
  Object.defineProperty(navigator,'clipboard',{configurable:true,value:clipboard});
  let mounted;
  try {
    const published=ctx.slots.entries('conversation.view');
    expect(published).toHaveLength(1);
    const row=published[0];
    expect(row.component).toBe(StatsView);
    expect(row.options).toMatchObject({id:'stats',order:40});
    expect(views[0].create().empty).toBe(EMPTY_STATS_SNAPSHOT);
    expect(definitions.map(d=>d.kind)).toEqual(['stats-step','stats-prompt','stats-turn-end','stats-code-mode','stats-compaction','stats-event']);
    const face=row.inject('s');
    mounted=mountComponent(row.component,root,{...face,t,useStats:bindSnapshotSelector(face.hooks.stats),
      usePreferences:bindSnapshotSelector(face.hooks.preferences),useProjection:()=>undefined});
    root.querySelector('button[aria-expanded="false"]').click();await tick();
    const copy=()=>root.querySelector('button[title="'+t('detail.copy.title')+'"]');
    copy().click();await tick();
    expect(clipboard.writeText).toHaveBeenLastCalledWith('one\ntwo');
    root.querySelector('button[title="'+t('detail.raw.title')+'"]').click();await tick();
    copy().click();expect(clipboard.writeText).toHaveBeenLastCalledWith(JSON.stringify({file_path:'/a/b/c.ts'},null,2));
    const pending=face.loadOlder();
    expect(face.loadOlder()).toBe(pending);
    await mounted.destroy();mounted=undefined;
    await expect(pending).resolves.toBe('retry');expect(binding.session.loadOlder).not.toHaveBeenCalled();
  } finally {
    await mounted?.destroy();await fiber.dispose();await slots.dispose();await ctx.fiber.dispose();root.remove();
    if(existing) Object.defineProperty(navigator,'clipboard',existing);else delete navigator.clipboard;
  }
});

windows('the Statistics image pill previews at 200 ms and opens immediately on keyboard-visible focus',async()=>{
  vi.useFakeTimers();
  const ctx=new Context(), root=document.body.appendChild(document.createElement('div'));
  const attachment={attachmentId:'sha256:test-image',mediaType:'image/png',bytes:12,width:2,height:2};
  const loadImage=vi.fn(async()=> 'blob:test-image');
  let mounted, matches;
  try {
    const assembler=createStatisticsAssembler(ctx);
    assembler.replaceWindow([
      event(1,'turn/start',{turn:1},1000),
      event(2,'user/message',{role:'user',id:'u',source:{kind:'user'},content:[{type:'image',attachment}]},1100),
      event(3,'step/start',{turn:1,step:1},1200),
      event(4,'step/end',{turn:1,step:1},1300),
      event(5,'turn/end',{turn:1,reason:{kind:'completed'}},1400),
    ],false);
    assembler.activateTarget('stats');assembler.flush();
    const preferences={mode:'newest',showTotals:false,showEvents:false,showContextDelta:false,contextMode:'latest'};
    mounted=mountComponent(StatsView,root,{t,useStats:select=>select(assembler.snapshot('stats')),
      usePreferences:select=>select(preferences),useProjection:()=>undefined,loadImage,cancel(){}});
    const pill=root.querySelector('button[title="'+t('imagePreview.hint')+'"]');
    const enter=new Event('pointerenter');
    Object.defineProperty(enter,'pointerType',{value:'pen'});
    pill.parentElement.dispatchEvent(enter);
    await vi.advanceTimersByTimeAsync(199);await tick();
    expect(loadImage).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);await tick();
    expect(loadImage).toHaveBeenCalledTimes(1);
    expect(loadImage).toHaveBeenCalledWith(attachment);
    window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'}));await tick();
    // jsdom has no native keyboard modality. Exercise both branches of the platform selector.
    const original=pill.matches.bind(pill);
    let keyboard=false;
    matches=vi.spyOn(pill,'matches').mockImplementation(selector=>selector===':focus-visible'?keyboard:original(selector));
    pill.dispatchEvent(new FocusEvent('focusin',{bubbles:true}));await tick();
    expect(loadImage).toHaveBeenCalledTimes(1);
    keyboard=true;
    pill.dispatchEvent(new FocusEvent('focusin',{bubbles:true}));await tick();
    expect(loadImage).toHaveBeenCalledTimes(2);
  } finally {
    matches?.mockRestore();await mounted?.destroy();await ctx.fiber.dispose();root.remove();vi.useRealTimers();
  }
});
