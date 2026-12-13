// Port check of packages/util/time (app/src/experimental/shared/util-time): the original package's six specs run unchanged
// with every source module replaced by its port. @js-temporal/polyfill and rrule resolve to the original's copies on both
// sides (vitest.config.mjs), so a spec's Temporal values are the port's.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/util-time.test.js
// Baseline (the original modules): UTIL_TIME_ORIGINAL=1 npx vitest run --config ... util-time.test.js
import {describe,expect,test,vi} from 'vitest';
const baseline=process.env.UTIL_TIME_ORIGINAL==='1';
const swap=(importOriginal,port)=>baseline?importOriginal():port();
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/util/time/src/index.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/experimental/shared/util-time/index.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/util/time/src/instant.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/experimental/shared/util-time/instant.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/util/time/src/duration.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/experimental/shared/util-time/duration.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/util/time/src/recurrence.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/experimental/shared/util-time/recurrence.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/util/time/src/cron.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/experimental/shared/util-time/cron.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/util/time/src/rrule.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/experimental/shared/util-time/rrule.js')));

test('the specs reach the port',async()=>{
  const original=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/util/time/src/index.ts');
  const recurrence=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/util/time/src/recurrence.ts');
  const port=await import('../../../app/src/experimental/shared/util-time/index.js');
  const portRecurrence=await import('../../../app/src/experimental/shared/util-time/recurrence.js');
  expect(original.Cron===port.Cron).toBe(!baseline);
  expect(original.RRule===port.RRule).toBe(!baseline);
  expect(recurrence.parseRecurrence===portRecurrence.parseRecurrence).toBe(!baseline);
});
const specs=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/util/time/tests/*.spec.ts');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
