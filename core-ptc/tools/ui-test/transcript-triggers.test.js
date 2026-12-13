import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'svelte';
import {expect,it} from 'vitest';
import {mockIPC,clearMocks} from '@tauri-apps/api/mocks';
import {TurnTriggerNodeView as Original} from '../../upstream/adapters/packages/client/ui-chat/src/client/chat/TurnTriggerNodeView.tsx';
import {TurnTriggerNodeView} from '../../app/src/transcript-triggers/index.js';
import {en,zh} from '../../app/src/ported/packages/client/ui-chat/src/client/locale.ts';
import Transcript from '../../app/src/SessionTranscript.svelte';
import {transcriptNoticeHistory} from '../../app/src/transcript-prompts/history.js';
import {mountComponent} from './mount.svelte.js';

const windows=it.runIf(process.platform==='win32');
const translate=locale=>(key,args={})=>locale[key].replace(/\{(\w+)\}/g,(token,k)=>k in args?String(args[k]):token);
const at=(seq,type,data,extra={})=>({type:'event',event:{seq,time:1700000000000+seq,type,data,...extra}});
const message=(id,source,text)=>({id,role:'user',source,content:text?[{type:'text',text}]:[]});
const scheduled=message('notice',{kind:'schedule'},'Recorded notification\nwith its original body.');
const human=message('human',{kind:'user'},'Ask');
const user=(seq,input)=>at(seq,'user/message',input,{surfaceOp:'append'});
const splice=(seq,target,inserted,removedCount=0,extra={})=>at(seq,'agent/inbox/spliced',{target,start:0,removedCount,inserted,...extra});
const page=(records,hasMore=false)=>({cursor:15,records,hasMore});
const start=at(2,'turn/start',{turn:1}),step=at(8,'step/start',{turn:1,step:1});
const historyNode=source=>({data:{source,seq:1,time:1700000000000,
  content:source.kind==='retry'?[]:scheduled.content}});

function shape(element){
  if(element.nodeType===3)return element.data;
  const attrs=[...element.attributes].filter(a=>!['class','id','aria-controls'].includes(a.name)).map(a=>[a.name,a.value]).sort();
  return [element.localName,attrs,[...element.childNodes].filter(n=>n.nodeType!==8&&(n.nodeType!==3||n.data!=='')).map(shape)];
}

windows('matches original trigger titles, glyphs, clock, compact receipts and accessible disclosure state on updates',async()=>{
  const a=document.body.appendChild(document.createElement('div')),b=document.body.appendChild(document.createElement('div'));
  const previous=globalThis.IS_REACT_ACT_ENVIRONMENT;globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const react=createRoot(a);let view;
  try{
    const families=[{kind:'schedule'},{kind:'goal'},{kind:'tool-jobs'},{kind:'cordis-host-runner'},
      {kind:'webhook',provider:'github'},{kind:'webhook',provider:'custom'},{kind:'team-message'},{kind:'agent-message'},
      {kind:'custom'},{kind:'subagent-settled',stopReason:'max-tokens'},{kind:'subagent-settled',stopReason:'future'},{kind:'retry'}];
    const props={node:historyNode(families[0]),t:translate(en)};
    act(()=>react.render(React.createElement(Original,props)));
    view=mountComponent(TurnTriggerNodeView,b,props);
    const id=b.querySelector('button').getAttribute('aria-controls');
    expect(id).toBeTruthy();
    for(const [i,source] of families.entries()){
      const update={node:historyNode(source),t:translate(i%2?en:zh)};
      act(()=>react.render(React.createElement(Original,update)));
      view.update(update);
      expect(shape(b.firstElementChild)).toEqual(shape(a.firstElementChild));
      if(source.kind==='retry'){expect(b.querySelector('button,time')).toBeNull();continue;}
      const button=b.querySelector('button');expect(button.getAttribute('aria-controls')).toBe(id);
      act(()=>a.querySelector('button').click());flushSync(()=>button.click());
      const open=button.getAttribute('aria-expanded')==='true';
      expect(b.querySelector('[id]')?.id).toBe(open?id:undefined);
      expect(shape(b.firstElementChild)).toEqual(shape(a.firstElementChild));
    }
  }finally{
    act(()=>react.unmount());await view?.destroy();globalThis.IS_REACT_ACT_ENVIRONMENT=previous;a.remove();b.remove();
  }
});

windows('only claimed inbox receipts wake turns across replay and older-page reconciliation',()=>{
  for(const [target,inserted,outcome,wakes] of [['next-turn',[scheduled],undefined,true],['next-step',[scheduled],undefined,true],
    ['next-turn',[scheduled],'canceled',false],['next-step',[scheduled,human],undefined,false]]){
    const before=[splice(1,target,inserted),start,splice(3,target,[],inserted.length,{outcome}),step];
    const record=user(11,scheduled),whole=transcriptNoticeHistory(),prepend=transcriptNoticeHistory();
    expect(prepend(page([record],true),[]).has(11)).toBe(false);
    for(const snapshot of [whole(page([...before,record]),[]),prepend(page(before),[record])])
      expect(snapshot.get(11)?.kind).toBe(wakes?'turn-trigger':undefined);
  }
});

windows('the packaged transcript replaces a context disclosure after loading the prior claim and closes its observation',async()=>{
  const later=[user(11,scheduled),user(15,message('retry',{kind:'retry'},''))];
  const before=[splice(1,'next-turn',[scheduled]),start,splice(3,'next-turn',[],1),step];
  const requests=[],closes=[];
  mockIPC((name,args)=>{
    if(name==='open_session_history')return 41;
    if(name==='close_session_history'){closes.push(args.lease);return;}
    if(name==='session_turn_outline')return '[]';
    if(name==='session_history_page'){
      requests.push(args.request.beforeSeq);
      return JSON.stringify(requests.length===1?page(later,true):page(before));
    }
    throw Error(name);
  });
  const root=document.body.appendChild(document.createElement('div'));let view;
  try{
    view=mountComponent(Transcript,root,{workspaceId:'w',sessionId:'s',language:'en',title:'Transcript',base:{close:'Close',retry:'Retry'},onClose(){}});
    await expect.poll(()=>root.querySelector('[data-generation-continuation]')?.textContent).toBe('Requested to continue generation');
    expect(root.querySelector('[data-turn-trigger]')).toBeNull();
    const older=[...root.querySelectorAll('button')].find(el=>el.textContent===en['chat.loadOlder']);
    older.click();
    await expect.poll(()=>root.querySelector('[data-turn-trigger] button')?.textContent).toContain('Automation task');
    const receipt=root.querySelector('article[data-seq="11"]');expect(receipt.querySelectorAll('button')).toHaveLength(1);
    flushSync(()=>receipt.querySelector('button').click());
    expect(receipt.querySelector('[data-context-text]').textContent).toBe(scheduled.content[0].text);
    expect(requests).toEqual([undefined,11]);
    await view.destroy();view=undefined;await expect.poll(()=>closes).toEqual([41]);
  }finally{await view?.destroy();root.remove();clearMocks();}
});
