// Parity of rune modules ported from React hooks: the original hook runs in a React probe, the port in HookProbe.svelte,
// with the same input; each step's record holds the projection `show` makes of the hook's result, that of the first
// result (kept as a caller may keep one: it must keep its values, as React's does), and the test's log.
import {appendFileSync} from 'node:fs';
import {expect} from 'vitest';
import {both} from './parity.js';
import HookProbe from './HookProbe.svelte';

/** The React probe: call the hook with the input, expose the result, show its projection and that of the first result. */
function ReactProbe({hook,input,show,expose,R}) {
  const result=hook(input);
  const kept=R.useRef(result).current;
  expose(result);
  return R.createElement(R.Fragment,null,R.createElement('pre',null,JSON.stringify(show(result))),R.createElement('pre',null,JSON.stringify(show(kept))));
}

/**
 * Compare one scenario.
 * @param hook - the original React hook, called as `hook(input)`.
 * @param create - the port, called as `create(() => input)` once; returns {current}, the result as the last flush shows it.
 * @param setup - (framework, log) => {input, show}; `input` may be updated by steps with `update({input})`.
 * @param steps - parity steps; `ctx.result()` returns the framework's latest result (React's render result, the port's
 *   `current`), which every call within one step acts on; `ctx.current()` reads it again at each call; `ctx.queue(input)`
 *   sets a new input within a `dispatch` batch without rendering it at once.
 * @returns the expected records.
 */
export async function compareHook(hook,create,setup,steps=[]) {
  const latest={};
  let owned,queued;
  const props=(framework,log,React)=>{
    const {input,show}=setup(framework,log);
    return {hook,create,input,show,expose:result=>{latest[framework]=result;},own:result=>{owned=result;},queue:set=>{queued=set;},R:React};
  };
  // `current()` reads the result anew at each call, as a caller reads renderHook's `result.current`: React's changes only
  // when it renders, the port's `current` only when it flushes.
  const wrapped=steps.map(([label,step])=>[label,ctx=>step({...ctx,result:()=>latest[ctx.framework],
    current:()=>ctx.framework==='react' ? latest.react : owned.current,
    // Queue a new input in the current batch: React renders it when the outer act ends, the port at the next flush.
    queue:input=>{if(ctx.framework==='react') ctx.update({input}); else queued(input);}})]);
  const [expected,actual]=await both(ReactProbe,HookProbe,props,wrapped);
  // HOOK_DUMP=<file> appends each scenario's expected records, one JSON line each, for reading what a scenario exercises.
  if(process.env.HOOK_DUMP) appendFileSync(process.env.HOOK_DUMP,JSON.stringify(expected)+'\n');
  expect(actual).toEqual(expected);
  return expected;
}
