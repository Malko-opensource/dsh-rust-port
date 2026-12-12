// Parity of rune modules ported from React hooks: the original hook runs in a React probe, the port in HookProbe.svelte,
// with the same input; each step's record holds the projection `show` makes of the hook's result and the test's log.
import {appendFileSync} from 'node:fs';
import {expect} from 'vitest';
import {both} from './parity.js';
import HookProbe from './HookProbe.svelte';

/** The React probe: call the hook with the input, expose the result, show its projection. */
function ReactProbe({hook,input,show,expose,R}) {
  const result=hook(input);
  expose(result);
  return R.createElement('pre',null,JSON.stringify(show(result)));
}

/**
 * Compare one scenario.
 * @param hook - the original React hook, called as `hook(input)`.
 * @param create - the port, called as `create(() => input)` once.
 * @param setup - (framework, log) => {input, show}; `input` may be updated by steps with `update({input})`.
 * @param steps - parity steps; `ctx.result()` returns the framework's latest hook result.
 * @returns the expected records.
 */
export async function compareHook(hook,create,setup,steps=[]) {
  const latest={};
  const props=(framework,log,React)=>{
    const {input,show}=setup(framework,log);
    return {hook,create,input,show,expose:result=>{latest[framework]=result;},R:React};
  };
  const wrapped=steps.map(([label,step])=>[label,ctx=>step({...ctx,result:()=>latest[ctx.framework]})]);
  const [expected,actual]=await both(ReactProbe,HookProbe,props,wrapped);
  // HOOK_DUMP=<file> appends each scenario's expected records, one JSON line each, for reading what a scenario exercises.
  if(process.env.HOOK_DUMP) appendFileSync(process.env.HOOK_DUMP,JSON.stringify(expected)+'\n');
  expect(actual).toEqual(expected);
  return expected;
}
