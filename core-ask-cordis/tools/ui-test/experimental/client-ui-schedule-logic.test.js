// Port check of the ui-schedule logic modules: the original package's specs of its pure modules run unchanged with each
// module replaced by its port (app/src/experimental/ui-schedule for the type-erased modules, the generated
// client-modules copies for the rest; the locale and recent-zone modules are the verbatim ported/ copies).
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-schedule-logic.test.js
// Baseline (the original modules): SCHEDULE_ORIGINAL=1 npx vitest run --config ... client-ui-schedule-logic.test.js
import {describe,expect,test,vi} from 'vitest';
const baseline=process.env.SCHEDULE_ORIGINAL==='1';
const swap=(importOriginal,port)=>baseline?importOriginal():port();
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/catalog-source.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/client/ui-schedule/src/client/catalog-source.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/clear-ended.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/client/ui-schedule/src/client/clear-ended.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/definition.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/client/ui-schedule/src/client/definition.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/session-link.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/client/ui-schedule/src/client/session-link.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/session-schedule-state.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/client/ui-schedule/src/client/session-schedule-state.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/task-record.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/client/ui-schedule/src/client/task-record.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/task-tab-bindings.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/client/ui-schedule/src/client/task-tab-bindings.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/recent-time-zones.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/ported/packages/client/ui-schedule/src/client/recent-time-zones.ts')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/task-manager-locales.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/ported/packages/client/ui-schedule/src/client/task-manager-locales.ts')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/schedule-format.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/experimental/ui-schedule/schedule-format.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/task-cron.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/experimental/ui-schedule/task-cron.js')));

test('the specs reach the ports',async()=>{
  const O='../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/';
  const format=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/schedule-format.ts');
  const cron=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/task-cron.ts');
  const source=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/catalog-source.ts');
  expect(format.taskName===(await import('../../../app/src/experimental/ui-schedule/schedule-format.js')).taskName).toBe(!baseline);
  expect(cron.cronPreview===(await import('../../../app/src/experimental/ui-schedule/task-cron.js')).cronPreview).toBe(!baseline);
  expect(source.createCatalogSource===(await import('../../../app/src/client-modules/packages/client/ui-schedule/src/client/catalog-source.js')).createCatalogSource).toBe(!baseline);
  void O;
});
const specs=import.meta.glob([
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/catalog-source.client.spec.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/clear-ended.client.spec.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/definition.client.spec.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/recent-time-zones.client.spec.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/schedule-format.client.spec.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/session-link.client.spec.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/session-schedule-state.client.spec.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/task-cron.client.spec.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/task-tab-bindings.client.spec.ts',
]);
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
