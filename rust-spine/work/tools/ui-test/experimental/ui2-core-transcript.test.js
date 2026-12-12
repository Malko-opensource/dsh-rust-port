// ui2-core transcript tails: SessionTranscript's completed-Turn tails come from the projected 'turn-tail' node
// (app/src/transcript-reasoning/chat-history.js over transcript-feedback/turn-tail.js tailData), so a reply frozen at
// interruption still closes its Turn (copy action and clock), and the per-Turn facts are indexed in one pass: the
// render time of a long completed history grows linearly with its Turns.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {mountComponent} from '../mount.svelte.js';
import Transcript from '../../../app/src/SessionTranscript.svelte';
import {completedTurn,interruptedTurn,serveHistory} from './ui2-core-history.js';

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
  // The completed Turn's tail is not the last Turn's, so it reveals on hover; the closing reply owns the actions.
  expect(first.getAttribute('data-actions-reveal')).toBe('hover');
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
