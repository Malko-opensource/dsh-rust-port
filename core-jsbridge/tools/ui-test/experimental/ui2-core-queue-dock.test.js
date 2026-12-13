// ui2-core step 1: parity of the `conversation.input.dock` 'queue' entry. The ORIGINAL React QueueDock
// (packages/client/ui-conversation/src/client/queue/QueueDock.tsx @ 841f76d) and the port
// (app/src/composer/QueueDock.svelte) get the same entry props: the Session snapshot and `inbox` projection sources,
// the injected queue operations, notices and image loader, the `conversation.user.text` Factory (a probe occurrence on
// both sides) and the conversation locale seat. Scripted edit/remove/steer/collapse steps compare DOM and the
// operation log after each step.
import {afterEach,expect,it} from 'vitest';
import {both,click,observe,store,translator,typeInto} from './experimental-ui-kit.js';
import {childSlots} from './parity.js';
import {QueueDock as Original} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-conversation/src/client/queue/QueueDock.tsx';
import QueueDock from '../../../app/src/composer/QueueDock.svelte';
import {en} from '../../../app/src/ported/packages/client/ui-conversation/src/client/locales.ts';

const t=translator(en);
const kit=childSlots('@deepseek-ai/dsh-client-ui-conversation',{},['conversation.user.text']);
afterEach(()=>{document.body.replaceChildren();});
const label=key=>`button[aria-label="${en[key]}"]`;
const text=(id,value,rpcId)=>({id,content:[{type:'text',text:value}],source:rpcId?{kind:'user',rpcId}:{kind:'user'}});

function scenario({rows=[text('m1','  first   queued  ')],running=true,subagent=null,pending=[],fail=false}={}) {
  const stores={};
  const props=(framework,log,React)=>{
    stores.session=store({sessionId:'s1',running,subagent,pendingSubmissions:pending});
    stores.inbox=store({'next-turn':rows,'next-step':[]});
    const useInbox=observe(stores.inbox,framework,React);
    return {t,renderFactorySlot:kit.renderFactorySlot(framework,React),
      useSession:observe(stores.session,framework,React),
      useProjection:key=>key==='inbox'?useInbox():undefined,
      updateQueue:async(itemId,action)=>{log.push(['updateQueue',itemId,action]);if(fail)throw Error('refused');},
      notify:(level,message)=>log.push(['notify',level,message]),
      loadImage:async attachment=>{log.push(['loadImage',attachment.attachmentId]);return 'blob:'+attachment.attachmentId;}};
  };
  return {stores,props};
}
const run=async(options,steps=[])=>{
  const s=scenario(options);
  const result=await both(Original,QueueDock,s.props,typeof steps==='function'?steps(s):steps,{svelte:{context:kit.context}});
  expect(result[1]).toEqual(result[0]);
  return result[0];
};

it('renders one queued row with the user-text preview and edits it through the inline editor',async()=>{
  const records=await run({},[
    ['edit',click(label('queue.edit'))],
    ['type',typeInto('textarea, input[type="text"], [contenteditable]','changed text')],
    ['save',click(label('queue.save'))],
  ]);
  expect(records.at(-1).log).toContainEqual(['updateQueue','m1',{kind:'edit',content:[{type:'text',text:'changed text'}]}]);
});

it('removes and steers, and reports a refused operation through the notice',async()=>{
  await run({},[['remove',click(label('queue.remove'))]]);
  const failed=await run({fail:true},[['steer',click(label('queue.steer'))]]);
  expect(failed.at(-1).log).toContainEqual(['notify','error',en['queue.steerFailed']]);
  await run({running:false});
});

it('collapses several rows behind the count header and shows local queued submissions as sending',async()=>{
  const pending=[{requestId:'r9',placement:'queued',text:'pending text',attachments:[]},
    {requestId:'r1',placement:'transcript',text:'in chat',attachments:[]}];
  await run({rows:[text('m1','one','r1'),text('m2','two')],pending},[
    ['expand',click('[aria-controls]')],
    ['collapse',click('[aria-controls]')],
  ]);
});

it('shows attachment thumbnails and files, refuses editing non-text rows, and hides actions for a closed subagent',async()=>{
  const rows=[{id:'m1',source:{kind:'user'},content:[{type:'image',attachment:{attachmentId:'img1',mediaType:'image/png'}},
    {type:'file',attachment:{attachmentId:'f1',name:'notes.md',bytes:2048}},{type:'text',text:'see files'}]}];
  const records=await run({rows},[['loaded',async()=>{await Promise.resolve();}]]);
  expect(JSON.stringify(records.at(-1).root)).toContain('blob:img1');
  await run({subagent:{address:{mode:'closed'}}});
  await run({rows:[]});
});
