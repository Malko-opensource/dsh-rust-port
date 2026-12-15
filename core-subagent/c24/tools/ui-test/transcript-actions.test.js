import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'svelte';
import {mockIPC,clearMocks} from '@tauri-apps/api/mocks';
import {expect,it,vi} from 'vitest';
import {MessageIconActions as Original} from '../../upstream/adapters/packages/client/ui-chat/src/client/chat/MessageIconActions.tsx';
import {MessageIconActions} from '../../app/src/transcript-actions/index.js';
import {en} from '../../app/src/ported/packages/client/ui-chat/src/client/locale.ts';
import Transcript from '../../app/src/SessionTranscript.svelte';
import {mountComponent} from './mount.svelte.js';

const windows=it.runIf(process.platform==='win32');
const t=(key,values={})=>en[key].replace(/\{(\w+)\}/g,(token,k)=>k in values?String(values[k]):token);
function installClipboard(writeText){
  const saved=Object.getOwnPropertyDescriptor(navigator,'clipboard');
  Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText}});
  return ()=>{if(saved)Object.defineProperty(navigator,'clipboard',saved);else delete navigator.clipboard;};
}
const caption=root=>[...root.querySelectorAll('button')].map(el=>[el.getAttribute('aria-label'),el.getAttribute('aria-disabled'),el.querySelector('use')?.getAttribute('href')]);
const dates=root=>root.querySelector('[data-clock]').textContent;

windows('original and converted message controls retain clock sides, branch gating, clipboard epochs and midnight updates',async()=>{
  vi.useFakeTimers();const now=new Date(2025,4,15,23,59,59,500);vi.setSystemTime(now);
  const a=document.body.appendChild(document.createElement('div')),b=document.body.appendChild(document.createElement('div'));
  const writes=[],pending=[],restore=installClipboard(value=>new Promise(resolve=>{writes.push(value);pending.push(resolve);}));
  const env=globalThis.IS_REACT_ACT_ENVIRONMENT;globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const react=createRoot(a),forkA=vi.fn(),forkB=vi.fn();let view,reactMounted=true;
  let props={text:'one',clock:'start',time:now.getTime(),extraActions:'extra',usageAction:'usage',branchUnavailable:true,t};
  function update(patch){
    props={...props,...patch};
    act(()=>react.render(React.createElement(Original,{...props,onBranch:forkA})));
    const next={...props,onBranch:forkB};
    if(view)view.update(next);else view=mountComponent(MessageIconActions,b,next);
  }
  function compare(){expect(dates(b)).toBe(dates(a));expect(caption(b)).toEqual(caption(a));}
  function copy(){act(()=>a.querySelector('button').click());flushSync(()=>b.querySelector('button').click());}
  async function settle(){await act(async()=>{for(const resolve of pending.splice(0))resolve();await Promise.resolve();});flushSync();}
  try{
    update({});compare();
    const clockBefore=dates(a);
    for(const root of [a,b]){
      const branch=root.querySelector('[aria-disabled=true]');
      expect(root.querySelector('[id="'+branch.getAttribute('aria-describedby')+'"]').textContent).toBe(t('message.branchUnavailable'));
    }
    copy();copy();expect(writes).toEqual(['one','one']);
    update({text:'two',clock:'end',branchUnavailable:false});compare();
    await settle();compare();
    expect(caption(b)[0][0]).toBe(t('copied'));
    copy();expect(writes).toHaveLength(2);
    act(()=>vi.advanceTimersByTime(1000));flushSync();compare();
    expect(dates(a)).not.toBe(clockBefore);expect(dates(b)).toContain(t('clock.md',{m:5,d:15}));
    expect(caption(b)[0][0]).toBe(t('copy'));
    act(()=>a.querySelectorAll('button')[1].click());flushSync(()=>b.querySelectorAll('button')[1].click());
    expect([forkA.mock.calls.length,forkB.mock.calls.length]).toEqual([1,1]);
    copy();expect(writes).toEqual(['one','one','two','two']);
    act(()=>react.unmount());reactMounted=false;await view.destroy();view=undefined;
    const timers=vi.getTimerCount();await settle();expect(vi.getTimerCount()).toBe(timers);
  }finally{
    if(reactMounted)act(()=>react.unmount());await view?.destroy();restore();a.remove();b.remove();
    globalThis.IS_REACT_ACT_ENVIRONMENT=env;vi.useRealTimers();
  }
});

windows('a loaded transcript copies the exact joined text from each durable user or steering message',async()=>{
  const text='  before\nafter  ',human={id:'h',role:'user',source:{kind:'user'},content:[{type:'text',text:'  before\n'},{type:'text',text:'after  '}]};
  const at=(seq,type,data,surfaceOp)=>({type:'event',event:{seq,type,time:1700000000000+seq,data,surfaceOp}});
  const entries=[at(1,'turn/start',{turn:1}),at(2,'step/start',{turn:1,step:1}),
    at(3,'user/message',{...human,id:'opening'},'append'),
    at(4,'agent/inbox/spliced',{target:'next-step',start:0,inserted:[human]}),
    at(5,'agent/inbox/spliced',{target:'next-step',start:0,removedCount:1,inserted:[]}),
    at(6,'user/message',human,'append'),
    at(7,'developer/message',{message:{id:'note',role:'developer',source:{kind:'note'},content:[{type:'text',text:'other'}]}},'append')];
  const writes=[],released=[],restore=installClipboard(async value=>{writes.push(value);});
  mockIPC((name,args)=>{
    if(name==='open_session_history')return 52;
    if(name==='session_turn_outline')return '[]';
    if(name==='session_history_page')return JSON.stringify({cursor:7,hasMore:false,records:entries});
    if(name==='close_session_history'){released.push(args.lease);return;}
    throw Error(name);
  });
  const root=document.body.appendChild(document.createElement('div'));let view;
  try{
    view=mountComponent(Transcript,root,{workspaceId:'w',sessionId:'s',language:'en',title:'Transcript',base:{close:'Close',retry:'Retry'},onClose(){}});
    await expect.poll(()=>root.querySelectorAll('[data-clock=start]').length).toBe(2);
    expect([...root.querySelectorAll('[data-chat-flow-kind]')].map(el=>el.dataset.chatFlowKind)).toEqual(['user','steering']);
    expect(root.querySelector('[data-seq="7"] [data-clock]')).toBeNull();
    expect(root.querySelector('[aria-label="'+t('message.branch')+'"]')).toBeNull();
    for(const button of root.querySelectorAll('[data-clock=start] button'))button.click();
    await expect.poll(()=>writes).toEqual([text,text]);
    await expect.poll(()=>root.querySelectorAll('[aria-label="'+t('copied')+'"]').length).toBe(2);
    await view.destroy();view=undefined;await expect.poll(()=>released).toEqual([52]);
  }finally{await view?.destroy();restore();clearMocks();root.remove();}
});
