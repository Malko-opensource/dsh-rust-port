import {expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {en} from '../../app/src/ported/packages/client/ui-chat/src/client/locale.ts';
import {SystemPromptNodeView} from '../../app/src/transcript-prompts/index.js';
import {transcriptPromptHistory} from '../../app/src/transcript-prompts/history.js';
import {mountComponent} from './mount.svelte.js';

function system(seq,values,source={},surfaceOp='append'){
  return {type:'event',event:{seq,time:seq,type:'system/message',surfaceOp,data:{turn:1,step:1,message:{
    role:'system',id:String(seq),source:{kind:'system-prompt',...source},content:values.map(text=>({type:'text',text})),
  }}}};
}
const page=(records,hasMore=false)=>({records,hasMore});
const t=(key,params={})=>en[key].replace(/\{(\w+)\}/g,(token,k)=>k in params?String(params[k]):token);

it.runIf(process.platform==='win32')('Chat only mounts section-attributed updates as older history establishes their position',async()=>{
  const history=transcriptPromptHistory(),target=document.body.appendChild(document.createElement('div'));
  const complete=system(1,['complete text']),
    update=system(3,['source text','retired notice','unattributed notice'],{reset:true,sections:[
      {name:'alpha',state:'active',order:1,contentIndex:0},{name:'beta',state:'retired',noticeIndex:[1]},
    ]}),
    unsectioned=system(4,['ordinary complete replacement']),
    header={type:'event',event:{seq:5,time:5,type:'request/header',data:{reason:'series',header:{config:{},tools:[]}}}};
  let rows=history(page([update,unsectioned,header],true),[]);
  expect([...rows.keys()]).toEqual([]);
  rows=history(page([complete]),[update,unsectioned,header]);
  expect([...rows.keys()]).toEqual([3]);
  const view=mountComponent(SystemPromptNodeView,target,{node:rows.get(3),t});
  try{
    expect(target.querySelector('[data-system-sources]').textContent).toBe('alpha, beta');
    expect(target.querySelector('[data-system-prompt-body]')).toBeNull();
    flushSync(()=>target.querySelector('button').click());
    const body=target.querySelector('[data-system-prompt-body]');
    expect(body.querySelector('[data-system-reset]')).toBeTruthy();
    expect(body.textContent).toContain('source text');
    expect(body.textContent).toContain('retired notice');
    expect(body.textContent).toContain('unattributed notice');
    expect(body.textContent).not.toContain('complete text');
    expect(body.textContent).not.toContain('ordinary complete replacement');
    flushSync(()=>target.querySelector('button').click());
    expect(target.querySelector('[data-system-prompt-body]')).toBeNull();
  }finally{await view.destroy();target.remove();}
});

it.runIf(process.platform==='win32')('a replacement with an unknown earlier endpoint retracts previously admitted section rows',()=>{
  const history=transcriptPromptHistory(),complete=system(10,['initial']),
    tagged=system(11,['value'],{sections:[{name:'alpha',order:1,contentIndex:0,state:'active'}]}),
    replacement=system(5,['replacement'],{}, {op:'replace',startSeq:2,endSeq:2});
  expect([...history(page([complete,tagged],true),[]).keys()]).toEqual([11]);
  expect([...history(page([replacement],true),[complete,tagged]).keys()]).toEqual([]);
  const first=system(1,['first']);
  expect([...history(page([first]),[replacement,complete,tagged]).keys()]).toEqual([11]);
});

it.runIf(process.platform==='win32')('loads and releases one normal transcript lease while reconciling section updates',async()=>{
  const {mockIPC,clearMocks}=await import('@tauri-apps/api/mocks');
  const {default:Transcript}=await import('../../app/src/SessionTranscript.svelte');
  const target=document.body.appendChild(document.createElement('div'));
  const complete=system(1,['full prior text']),update=system(7,['new section'],{
    sections:[{name:'history',state:'active',order:1,contentIndex:0}],
  });
  const calls=[],releases=[];
  mockIPC((name,args)=>{
    if(name==='open_session_history')return 89;
    if(name==='session_turn_outline')return '[]';
    if(name==='close_session_history'){releases.push(args.lease);return;}
    if(name==='session_history_page'){
      expect(args.lease).toBe(89);calls.push(args.request.beforeSeq);
      return JSON.stringify({cursor:7,...(calls.length===1?page([update],true):page([complete]))});
    }
    throw Error(name);
  });
  let view;
  try{
    view=mountComponent(Transcript,target,{workspaceId:'work',sessionId:'session',title:'Transcript',
      language:'en',base:{retry:'Retry',close:'Close'},onClose(){}});
    const earlier=()=>[...target.querySelectorAll('button')].find(b=>b.textContent===en['chat.loadOlder']);
    await expect.poll(()=>Boolean(earlier())).toBe(true);
    expect(target.querySelector('[data-system-sources]')).toBeNull();
    earlier().click();
    await expect.poll(()=>target.querySelector('[data-system-sources]')?.textContent).toBe('history');
    flushSync(()=>target.querySelector('article [aria-expanded=false]').click());
    expect(target.querySelector('[data-system-prompt-body]').textContent).toContain('new section');
    expect(target.textContent).not.toContain('full prior text');
    expect(calls).toEqual([undefined,7]);
    await view.destroy();view=undefined;
    await expect.poll(()=>releases).toEqual([89]);
  }finally{await view?.destroy();target.remove();clearMocks();}
});
