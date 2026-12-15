import {expect,it} from 'vitest';
import {mockIPC,clearMocks} from '@tauri-apps/api/mocks';
import {en,zh} from '../../app/src/ported/packages/client/ui-chat/src/client/locale.ts';
import Transcript from '../../app/src/SessionTranscript.svelte';
import {transcriptNoticeHistory} from '../../app/src/transcript-prompts/history.js';
import {mountComponent} from './mount.svelte.js';

const windows=it.runIf(process.platform==='win32');
const at=(seq,type,data,extra={})=>({type:'event',event:{seq,time:1700000000000+seq,type,data,...extra}});
const end=(seq,turn,reason)=>at(seq,'turn/end',{turn,reason});
const page=(records,hasMore=false)=>({records,hasMore,cursor:31});
const capped=end(6,1,{kind:'max-tokens'});
const prefix=[at(1,'turn/start',{turn:1}),at(2,'step/start',{turn:1,step:1}),
  at(3,'assistant/message',{turn:1,step:1,stream:[],message:{role:'assistant',id:'a',
    source:{kind:'model',provider:'fixture',model:'model'},content:[{type:'text',text:'truncated answer'}]}},{surfaceOp:'append'}),
  at(4,'step/end',{turn:1,step:1})];
const intervening=at(5,'developer/message',{turn:1,step:1,message:{role:'developer',id:'d',
  source:{kind:'fixture'},content:[{type:'text',text:'later developer context'}]}},{surfaceOp:'append'});

windows('recovering the closing assistant repositions the retained cap notice from the original event sequence',()=>{
  const history=transcriptNoticeHistory(),later=[intervening,capped];
  expect(history(page(later,true),[]).get(6).anchorSeq).toBe(6);
  const notices=history(page(prefix),later);
  expect([...notices.keys()]).toEqual([6]);
  expect(notices.get(6)).toMatchObject({anchorSeq:3.05,kind:'turn-max-tokens',data:{seq:6,turn:1,step:1}});
});

windows('mounts localized terminal outcomes in the normal paged transcript and retains only visible original rows',async()=>{
  const later=[intervening,capped,
    end(9,2,{kind:'error',error:{code:'AUTH',message:'raw-auth-detail'}}),
    end(12,3,{kind:'interrupted'}),
    end(15,4,{kind:'aborted',reason:{kind:'hook',reason:'deepseek-account/signed-out'}}),
    end(18,5,{kind:'aborted',reason:{kind:'user'}}),
    end(21,6,{kind:'completed'}),
    end(24,7,{kind:'error',error:{code:'TRANSPORT',message:'could not connect'}}),
    end(27,8,{kind:'error',error:{code:'ACCOUNT_QUOTA',message:'quota detail'}}),
    end(30,9,{kind:'error',error:{message:'without code'}})];
  const pages=[],releases=[];
  mockIPC((name,args)=>{
    if(name==='open_session_history')return 91;
    if(name==='close_session_history'){releases.push(args.lease);return;}
    if(name==='session_turn_outline')return '[]';
    if(name==='session_history_page'){
      expect(args.lease).toBe(91);pages.push(args.request.beforeSeq);
      return JSON.stringify(pages.length===1?page(later,true):page(prefix));
    }
    throw Error(name);
  });
  const root=document.body.appendChild(document.createElement('div'));
  const row=seq=>root.querySelector('article[data-seq="'+seq+'"]');
  const seqs=()=>[...root.querySelectorAll('article')].map(n=>Number(n.dataset.seq));
  let view;
  try{
    view=mountComponent(Transcript,root,{workspaceId:'w',sessionId:'s',title:'Transcript',language:'en',base:{close:'Close',retry:'Retry'},onClose(){}});
    await expect.poll(()=>row(6)?.querySelector('[role=status]')?.textContent).toContain(en['message.maxTokens.hint']);
    expect(seqs()).toEqual([5,6,9,12,15,24,27,30]);
    const older=[...root.querySelectorAll('button')].find(el=>el.textContent===en['chat.loadOlder']);
    older.click();
    await expect.poll(seqs).toEqual([3,6,5,9,12,15,24,27,30]);
    expect(row(6).querySelector('[data-state=warning]')).toBeTruthy();
    expect(row(9).querySelector('[data-state=error]')).toBeTruthy();
    expect(row(9).textContent).toContain(en['message.failure.auth']);
    expect(root.textContent).not.toContain('raw-auth-detail');
    expect(row(12).textContent).toContain(en['message.taskStopped']);
    expect(row(12).querySelector('code')).toBeNull();
    expect(row(15).querySelector('code').textContent).toBe('ACCOUNT_SIGNED_OUT');
    expect(row(24).textContent).toContain('could not connect');
    expect(row(27).textContent).toContain(en['message.failure.quota']);
    expect(row(30).querySelector('code')).toBeNull();
    view.update({language:'zh'});
    // Pinned chat-view.client.spec.tsx compares the complete localized status text.
    expect(row(6).querySelector('[role=status]').textContent).toBe('已达到输出 token 上限回答被截断，已有输出保留在对话中。发送“继续”可让模型接着输出。');
    expect(row(9).querySelector('[role=status]').textContent).toBe('本轮运行失败API 密钥无效AUTH');
    expect(row(27).querySelector('[role=status]').textContent).toBe('本轮运行失败当前请求的额度已用尽ACCOUNT_QUOTA');
    expect(row(27).querySelector('button,[role=alert],[role=dialog]')).toBeNull();
    expect(row(12).textContent).toContain(zh['message.failure.interrupted']);
    expect(row(15).textContent).toContain(zh['message.failure.accountSignedOut']);
    expect(pages).toEqual([undefined,5]);
    await view.destroy();view=undefined;
    await expect.poll(()=>releases).toEqual([91]);
  }finally{await view?.destroy();root.remove();clearMocks();}
});

windows('retains one retry row as live history starts a retry, schedules another, and closes the turn', async () => {
  const coords = {turn: 1, step: 1};
  const retry = {...coords, retryId:'retry-chain', provider:'fixture', mode:'normal', policyKey:'policy', retry:1,
    maxRetries:5, delayMs:3000, failure:{code:'TRANSPORT',message:'Connection closed'}};
  const earlier = [at(0,'turn/start',{turn:1}), at(1,'step/start',coords),
    at(2,'request/header',{...coords, reason:'initial', header:{config:{provider:'fixture',model:'retry-model'},tools:[]}})];
  const scheduled = [at(3,'llm/retry',retry)];
  const started = at(4,'llm/retry-started',{...coords,retryId:retry.retryId,retry:1});
  const second = at(5,'llm/retry',{...retry,retry:2,delayMs:5000});
  const closed = [at(6,'step/end',coords),end(7,1,{kind:'aborted',reason:{kind:'user'}})];
  let advance;
  mockIPC((name,args)=>{
    if(name==='open_session_history')return 91;
    if(name==='close_session_history')return;
    if(name==='session_turn_outline')return '[]';
    if(name==='session_history_page'){
      return JSON.stringify(args.request.beforeSeq === undefined
        ? {records:scheduled,cursor:3,hasMore:true} : {records:earlier,cursor:0,hasMore:false});
    }
    if(name==='session_output_next')return new Promise(resolve=>{advance=resolve;});
    if(name==='session_history_tail'){
      const through = [started,second,...closed].filter(({event}) => args.through >= event.seq);
      const after = through.filter(({event}) => args.after < event.seq);
      return JSON.stringify({records:after,cursor:args.through,outline:[],queue:[]});
    }
    throw Error(name);
  });
  const root = document.body.appendChild(document.createElement('div'));
  let view;
  const row = () => root.querySelector('[data-retry-row]');
  const dialog = () => document.querySelector('[role=dialog][aria-label="Request #1"]');
  const status = () => row()?.querySelector('[role=status]')?.textContent;
  async function publish(durableCursor,revision){
    await expect.poll(()=>typeof advance).toBe('function');
    const send=advance;
    advance=undefined;
    send(JSON.stringify({durableCursor,revision,running:durableCursor<7}));
  }
  try{
    view=mountComponent(Transcript,root,{workspaceId:'w',sessionId:'s',title:'Transcript',language:'en',base:{close:'Close',retry:'Retry'},onClose(){}});
    await expect.poll(status).toContain('(1/5)');
    expect(row().getAttribute('data-active')).toBeTruthy();
    const button=row().querySelector('button');
    expect(button.getAttribute('aria-expanded')).toBe('false');
    button.click();
    await expect.poll(()=>button.getAttribute('aria-expanded')).toBe('true');
    expect(root.querySelector('[id="'+button.getAttribute('aria-controls')+'"]').textContent).toContain(retry.failure.message);
    [...row().querySelectorAll('button')].find(button => button.textContent.trim() === en['message.retry.inspect']).click();
    await expect.poll(()=>dialog()?.textContent).toContain('retry-model');
    const options = [...dialog().querySelectorAll('[role=tab]')].find(tab => tab.textContent === 'Options');
    options.click();
    await expect.poll(()=>dialog().querySelector('[role=tabpanel]:not([hidden])').textContent).toContain('"model": "retry-model"');
    dialog().querySelector('[role=tab]').click();
    await publish(4,1);
    await expect.poll(()=>row()?.getAttribute('data-active')).toBeTruthy();
    await publish(5,2);
    await expect.poll(status).toContain('(2/5)');
    await expect.poll(()=>dialog()?.textContent).toContain('5.00 s');
    await publish(7,3);
    await expect.poll(status).toContain(en['message.retry.cancelled']);
    expect(row().hasAttribute('data-active')).toBe(false);
    expect(root.querySelectorAll('[data-retry-row]')).toHaveLength(1);
    expect(row().querySelector('button')).toBe(button);
    await expect.poll(()=>dialog()?.textContent).toContain('Failed');
    dialog().querySelector('button[aria-label="Close"]').click();
    await expect.poll(dialog).toBeNull();
  }finally{
    await view?.destroy();
    advance?.(null);
    root.remove();
    clearMocks();
  }
});

windows('opens the trajectory tab and searches both the existing and newly loaded event records', async () => {
  const coords={turn:2,step:1};
  const older=prefix.map(record => record.event.type !== 'assistant/message' ? record
    : {...record,event:{...record.event,data:{...record.event.data,message:{
      ...record.event.data.message,content:[{type:'text',text:'earlier transcript entry'}],
    }}}});
  const recent=[at(10,'turn/start',{turn:2}),at(11,'step/start',coords),
    at(12,'assistant/message',{...coords,stream:[],message:{role:'assistant',id:'b',
      source:{kind:'model',provider:'fixture',model:'model'},content:[{type:'text',text:'**latest** result'}]}},{surfaceOp:'append'}),
    at(13,'tool/call',{...coords,callId:'read-notes',name:'read',arguments:'{"path":"notes.txt"}'}),
    at(14,'tool/result',{...coords,message:{id:'read-result',role:'tool',toolCallId:'read-notes',
      source:{kind:'tool',callId:'read-notes'},content:[{type:'text',text:'recorded file'}]}},{surfaceOp:'append'}),
    at(15,'step/end',coords),end(16,2,{kind:'completed'}),
    at(17,'compaction/start',{compactionId:'compact',turn:null}),
    at(18,'compaction/summary',{compactionId:'compact',turn:null,summary:[{type:'text',text:'recorded summary'}],
      provider:'fixture',model:'compact-model',usage:{inputTokens:3,outputTokens:2}}),
    at(19,'compaction/end',{compactionId:'compact',turn:null})];
  const requests=[];
  mockIPC((name,args)=>{
    if(name==='open_session_history')return 91;
    if(name==='close_session_history')return;
    if(name==='session_turn_outline')return '[]';
    if(name==='session_output_next')return 'null';
    if(name==='session_history_page'){
      requests.push(args.request.beforeSeq);
      return JSON.stringify(args.request.beforeSeq === undefined
        ? {records:recent,cursor:19,hasMore:true} : {records:older,cursor:4,hasMore:false});
    }
    throw Error(name);
  });
  const root=document.body.appendChild(document.createElement('div'));
  let view;
  const trajectory=()=>root.querySelector('[role=tabpanel]:not([hidden])');
  const available=()=>[...trajectory().querySelectorAll('[data-trajectory-record]')].map(record=>record.textContent);
  const switchTo=name=>[...root.querySelectorAll('[role=tab]')].find(tab=>tab.textContent===name).click();
  try{
    view=mountComponent(Transcript,root,{workspaceId:'w',sessionId:'s',title:'Transcript',language:'en',
      base:{close:'Close',retry:'Retry'},onClose(){}});
    await expect.poll(()=>root.querySelector('article[data-seq="12"]')).toBeTruthy();
    switchTo('Trajectory');
    await expect.poll(()=>available().join(' ')).toContain('latest result');
    expect(trajectory().querySelector('[aria-label="Trajectory timeline"] button')).toBeTruthy();
    const load=[...trajectory().querySelectorAll('button')].find(button=>button.textContent==='Load earlier history');
    load.click();
    await expect.poll(()=>available().join(' ')).toContain('earlier transcript entry');
    const query=trajectory().querySelector('input[type=search]');
    query.value='latest';
    query.dispatchEvent(new Event('input',{bubbles:true}));
    await expect.poll(available).toHaveLength(1);
    [...trajectory().querySelectorAll('[data-trajectory-record]')][0].click();
    await expect.poll(()=>trajectory().querySelector('aside')?.textContent).toContain('**latest** result');
    query.value='recorded file';
    query.dispatchEvent(new Event('input',{bubbles:true}));
    await expect.poll(available).toHaveLength(1);
    trajectory().querySelector('[data-trajectory-record]').click();
    await expect.poll(()=>trajectory().querySelector('aside')?.textContent).toContain('recorded file');
    query.value='recorded summary';
    query.dispatchEvent(new Event('input',{bubbles:true}));
    await expect.poll(available).toHaveLength(1);
    trajectory().querySelector('[data-trajectory-record]').click();
    await expect.poll(()=>trajectory().querySelector('aside')?.textContent).toContain('recorded summary');
    [...trajectory().querySelectorAll('aside button')].find(button=>button.textContent==='Summary').click();
    const dialog=()=>document.querySelector('[role=dialog][aria-modal=true]');
    await expect.poll(()=>dialog()?.textContent).toContain('compact-model');
    dialog().querySelector('[aria-label=Close]').click();
    switchTo('Chat');
    await expect.poll(()=>root.querySelector('article[data-seq="3"]')).toBeTruthy();
    expect(requests).toEqual([undefined,10]);
  }finally{await view?.destroy();root.remove();clearMocks();}
});
