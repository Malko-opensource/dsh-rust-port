// Port checks of ui-schedule's public metadata that the original specs leave open (Codex sched1 NITs, surviving mutants):
// the slot contributions the entry registers (slot, id, order, locale), compared with the original entry's against one
// recording context, and util-time's exported cron search horizon.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-schedule-registration.test.js
import {expect,test} from 'vitest';

const original=await import('@dsh-original/packages/client/ui-schedule/src/client/index.ts');
const port=await import('../../../app/src/experimental/ui-schedule/register.js');

/**
 * Run one entry's `apply` against a context that grants every access, runs every slot injection at once, and records
 * each slot registration; any other service is an inert stand-in.
 */
function registrations(entry) {
  const recorded=[];
  const inert=()=>new Proxy(function(){},{
    get:(_,key)=>key==='then' || typeof key==='symbol' ? undefined : inert(),
    apply:()=>inert(),construct:()=>inert(),
  });
  const ctx=new Proxy({},{get(_,key) {
    if(key==='slots') return {
      inject:(_name,inject)=>{ inject(); return ()=>{}; },
      register:(options)=>{ recorded.push({name:options.name,id:options.id,order:options.order,locale:options.locale}); return ()=>{}; },
    };
    if(key==='remoteAccess') return {whenAccess:(_key,body)=>{ for(const _ of body()); return ()=>{}; }};
    return typeof key==='symbol' || key==='then' ? undefined : inert();
  }});
  entry.apply(ctx);
  return recorded;
}

test('the entry registers the same slot contributions, ids, orders and locales as the original',()=>{
  const expected=registrations(original);
  expect(expected.find(entry=>entry.name==='conversation.session.header.utilities')).toEqual(
    {name:'conversation.session.header.utilities',id:'schedule-catalog',order:-5,locale:expect.anything()});
  expect(registrations(port)).toEqual(expected);
});

test('util-time exports the cron search horizon the original does',async()=>{
  const {CRON_SEARCH_HORIZON_YEARS}=await import('@dsh-original/packages/util/time/src/index.ts');
  expect(CRON_SEARCH_HORIZON_YEARS).toBe(400);
  expect((await import('../../../app/src/experimental/shared/util-time/index.js')).CRON_SEARCH_HORIZON_YEARS).toBe(CRON_SEARCH_HORIZON_YEARS);
});
