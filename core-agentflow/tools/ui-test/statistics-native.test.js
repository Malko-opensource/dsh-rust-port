import {expect,it,vi} from 'vitest';
import {mockIPC, clearMocks} from '@tauri-apps/api/mocks';
import {Context} from '../../app/src/ported/vendor/cordis/src/index.js';
import Transcript from '../../app/src/SessionTranscript.svelte';
import {mountComponent} from './mount.svelte.js';

const windows=it.runIf(process.platform==='win32');
const id='@deepseek-ai/dsh-experimental-client-ui-stats';
const event=(seq,type,data)=>({type:'event',event:{seq,type,data,time:1000+seq}});
const turn=n=>[event(n*10,'turn/start',{turn:n}),event(n*10+1,'user/message',{id:'p'+n,role:'user',source:{kind:'user'},content:[{type:'text',text:'Prompt '+n}]}),
  event(n*10+2,'step/start',{turn:n,step:1}),event(n*10+3,'step/end',{turn:n,step:1}),event(n*10+4,'turn/end',{turn:n,reason:{kind:'completed'}})];
const wait=fn=>vi.waitFor(fn);
windows('keeps native Statistics profile-gated, consumes prepared pages, and appends only through the live session lease',async()=>{
  let nextOutput,older,closed=0;
  const first=turn(2), tail=turn(3);
  mockIPC((cmd,args)=>{
    if(cmd==='open_session_history')return 91;
    if(cmd==='close_session_history'){closed++;return;}
    if(cmd==='session_turn_outline')return '[]';
    if(cmd==='session_output_next')return new Promise(resolve=>{nextOutput=resolve;});
    if(cmd==='session_history_page'){
      if(args.request.beforeSeq===undefined)return JSON.stringify({records:first,cursor:24,hasMore:true});
      return new Promise(resolve=>{older=()=>resolve(JSON.stringify({records:turn(1),cursor:10,hasMore:false}));});
    }
    if(cmd==='session_history_tail'){
      expect(args).toMatchObject({lease:91,after:24,through:34});
      return JSON.stringify({records:tail,cursor:34,outline:[],queue:[]});
    }
    throw Error(cmd);
  });
  const ctx=new Context(), listeners=new Set();
  const subscribe=fn=>{listeners.add(fn); return ()=>listeners.delete(fn);};
  const modules={manifest:{plugins:[]},subscribeModules:subscribe,entries:{state:{subscribe}}};
  ctx.provide('modules',modules);
  const root=document.body.appendChild(document.createElement('div'));
  const tabs=()=>[...root.querySelectorAll('[role="tab"]')];
  const statsTab=()=>tabs().find(tab=>tab.textContent==='Statistics');
  const toggle=value=>{modules.manifest={plugins:value?[{id}]:[]};for(const fn of listeners)fn();};
  let component;
  try {
    component=mountComponent(Transcript,root,{commandContext:ctx,workspaceId:'w',sessionId:'s',language:'en',title:'History',base:{close:'Close'},onClose(){}});
    await wait(()=>expect(listeners.size).toBeGreaterThan(0));
    expect(statsTab()).toBeUndefined();
    toggle(true);await wait(()=>expect(statsTab()).toBeDefined());statsTab().click();
    await wait(()=>expect(root.querySelector('tr[data-turn="2"]')).toBeTruthy());
    root.querySelector('[data-conversation-composer-overlay] [role="region"]').dispatchEvent(new WheelEvent('wheel',{deltaY:-10,bubbles:true}));
    await wait(()=>expect(older).toBeTypeOf('function'));
    expect(root.querySelector('tr[data-turn="1"]')).toBeNull();
    older();await wait(()=>expect(root.querySelector('tr[data-turn="1"]')).toBeTruthy());
    nextOutput(JSON.stringify({revision:1,running:true,durableCursor:34}));
    await wait(()=>expect(root.querySelector('tr[data-turn="3"]')).toBeTruthy());
    toggle(false);await wait(()=>expect(statsTab()).toBeUndefined());
    expect(root.querySelector('tr[data-turn="3"]')).toBeNull();
    expect(tabs().find(tab=>tab.getAttribute('aria-selected')==='true')?.textContent).toBe('Chat');
    toggle(true);await wait(()=>expect(statsTab()).toBeDefined());statsTab().click();
    await wait(()=>expect([...root.querySelectorAll('tr[data-turn]')].map(row=>row.dataset.turn)).toEqual(['1','2','3']));
  } finally {
    await component?.destroy();nextOutput?.(null);await ctx.fiber.dispose();root.remove();clearMocks();
  }
  expect(closed).toBe(1);expect(listeners.size).toBe(0);
});
