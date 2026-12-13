// ui2-core transcript tails: SessionTranscript's completed-Turn tails come from the projected 'turn-tail' node
// (app/src/transcript-reasoning/chat-history.js over transcript-feedback/turn-tail.js tailData), so a reply frozen at
// interruption still closes its Turn (copy action and clock), and the per-Turn facts are indexed in one pass: the
// render time of a long completed history grows linearly with its Turns.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {mountComponent} from '../mount.svelte.js';
import Transcript from '../../../app/src/SessionTranscript.svelte';
import {at,completedTurn,interruptedTurn,serveHistory} from './ui2-core-history.js';
import {transcriptChatHistory} from '../../../app/src/transcript-reasoning/chat-history.js';

const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();});

async function mount(records) {
  cleanups.push((await serveHistory({s:{workspace:'w',records}})).cleanup);
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(Transcript,target,{workspaceId:'w',sessionId:'s',title:'T',language:'en',
    base:{close:'Close',retry:'Retry',cancel:'Cancel'},onClose(){}});
  cleanups.push(()=>view.destroy());
  return target;
}
const tails=target=>[...target.querySelectorAll('[data-turn-tail]')];
const copy=tail=>tail.querySelector('button svg[data-icon*="copy"]');

it('a reply frozen at interruption closes its Turn: the tail keeps the copy action and clock',async()=>{
  const target=await mount([...completedTurn(1,1),...interruptedTurn(2,10,'Partial answer')]);
  await expect.poll(()=>tails(target).length).toBe(2);
  const [first,second]=tails(target);
  expect(copy(first)).toBeTruthy();
  expect(second.getAttribute('data-turn-tail')).toBe('2');
  expect(copy(second)).toBeTruthy();
  expect(second.querySelector('[data-clock="end"]').textContent).toMatch(/\d/);
  // The completed Turn's tail is not the last Turn's, so it reveals on hover. The facts come from the projected Chat
  // nodes (TurnTailNodeView.tsx:31-39): the interrupted Turn's last content is its projected stop notice after the
  // frozen reply, so its tail reveals on hover too and the branch is locked.
  expect(first.getAttribute('data-actions-reveal')).toBe('hover');
  expect(second.getAttribute('data-actions-reveal')).toBe('hover');
});

it('the last Turn ending with its reply keeps its tail actions shown; an earlier Turn reveals them on hover',async()=>{
  const target=await mount([...completedTurn(1,1),...completedTurn(2,10)]);
  await expect.poll(()=>tails(target).length).toBe(2);
  expect(tails(target).map(tail=>tail.getAttribute('data-actions-reveal'))).toEqual(['hover','always']);
});

it('a new Turn that started without a visible node yet already takes the last-Turn reveal from the previous reply (the projection timeline)',async()=>{
  const target=await mount([...completedTurn(1,1),at(10,'turn/start',{turn:2})]);
  await expect.poll(()=>tails(target).length).toBe(1);
  expect(tails(target)[0].getAttribute('data-actions-reveal')).toBe('hover');
});

/** Median mount-through-render time of a history of `turns` completed Turns. */
async function renderTime(turns,runs=3) {
  const records=Array.from({length:turns},(_,index)=>completedTurn(index+1,index*10+1)).flat();
  const times=[];
  for(let run=0;run<runs;run++) {
    const start=performance.now();
    const target=await mount(records);
    await expect.poll(()=>tails(target).length,{interval:1,timeout:30000}).toBe(turns);
    times.push(performance.now()-start);
    for(const cleanup of cleanups.splice(0).reverse()) await cleanup();
    document.body.replaceChildren();
    flushSync();
  }
  return times.sort((a,b)=>a-b)[Math.floor(runs/2)];
}

it('renders 100 completed Turns in time linear in the Turns (25 vs 100)',async()=>{
  await renderTime(10,1);
  const small=await renderTime(25);
  const large=await renderTime(100);
  // Linear work grows about 4x; the former per-tail scan of the whole history grew it about 16x.
  process.stdout.write('ui2-core tail timing 25='+small.toFixed(0)+'ms 100='+large.toFixed(0)+'ms ratio='+(large/small).toFixed(2)+'\n');
  expect(large/small).toBeLessThan(8);
});

it('an interrupted settlement inserts its durable entry by seq in one change, after a later durable event already arrived',()=>{
  const apply=transcriptChatHistory();
  const records=[at(1,'turn/start',{turn:1}),
    at(2,'user/message',{id:'u1',source:{kind:'user'},content:[{type:'text',text:'Q'}]},{surfaceOp:'append'}),
    at(3,'step/start',{turn:1,step:1})];
  apply({records,hasMore:false,cursor:1},[]);
  const chunk=(gap,chunk)=>({type:'transient',event:{type:'assistant/live-chunk',seq:3+1-1/(gap+1),time:100+gap,
    data:{attemptId:'a1',turn:1,step:1,chunk}}});
  let rows=apply.live([chunk(1,{type:'block-start',index:0,blockType:'text'}),chunk(2,{type:'text-delta',index:0,text:'Part'})]);
  expect([...rows.chat.nodes.values()].filter(node=>node.kind==='assistant-step').map(node=>node.data.status)).toEqual(['running']);
  // seq 5 (the Turn end) arrived while the settlement for seq 4 was held.
  rows=apply({records:[at(5,'turn/end',{turn:1,reason:{kind:'interrupted'}})],hasMore:false,cursor:1},records,true);
  const settlement=at(4,'assistant/message',{turn:1,step:1,stream:[],
    message:{role:'assistant',id:'a1',source:{kind:'model',provider:'p',model:'m'},content:[{type:'text',text:'Part'}]}},{surfaceOp:'append'});
  rows=apply.settle('a1',settlement);
  expect(apply.liveEntries()).toEqual([]);
  const steps=[...rows.chat.nodes.values()].filter(node=>node.kind==='assistant-step');
  expect(steps.map(node=>[node.data.status,node.data.finalNode?.seq])).toEqual([['settled',4]]);
  expect(rows.get('assistant:4')).toBe(steps[0]);
  // A rebuild of the accepted window keeps the entry at its seq, before the Turn end.
  expect(rows.get('tail:5')?.kind).toBe('turn-tail');
});
