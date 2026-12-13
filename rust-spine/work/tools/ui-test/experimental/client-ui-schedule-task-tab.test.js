// Port check of ui-schedule task tab body and chip: the original package's specs run unchanged, each original module they reach
// replaced by its port (schedule-swap.js), the ported CSS modules mapped to the original stylesheets.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-schedule-task-tab.test.js
// Baseline (the original modules): SCHEDULE_ORIGINAL=1 npx vitest run --config ... client-ui-schedule-task-tab.test.js
import {describe,expect,test,vi} from 'vitest';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/ScheduleTaskTab.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('ScheduleTaskTab.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/ScheduleTaskTabTitle.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('ScheduleTaskTabTitle.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskDetail.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('TaskDetail.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskEditorFields.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('TaskEditorFields.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/DeliveryHistory.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('DeliveryHistory.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/editor-store.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('editor-store.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/schedule-format.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('schedule-format.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/schedule-create-card.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('schedule-create-card.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/schedule-turn.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('schedule-turn.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/task-cron.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('task-cron.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/editor-timing.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('editor-timing.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/catalog-source.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('catalog-source.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/clear-ended.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('clear-ended.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/definition.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('definition.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/session-link.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('session-link.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/session-schedule-state.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('session-schedule-state.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/task-record.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('task-record.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/task-tab-bindings.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('task-tab-bindings.ts',importOriginal)));
vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/ClockPicker.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('ClockPicker.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/DatePicker.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('DatePicker.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/PickerPopover.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('PickerPopover.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/ScheduleCatalogAction.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('ScheduleCatalogAction.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/ScheduleCreateCard.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('ScheduleCreateCard.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/ScheduleTurnCard.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('ScheduleTurnCard.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/SessionScheduleMark.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('SessionScheduleMark.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('TaskManagerPage.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/TaskMenu.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('TaskMenu.module.css')));
vi.mock('../../../app/src/ported/packages/client/ui-primitives/src/client/focus.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.focus(importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./schedule-swap.js').then(m=>m.testing(importOriginal)));
const baseline=process.env.SCHEDULE_ORIGINAL==='1';
test('the specs reach the ports',async()=>{
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/ScheduleTaskTab.tsx')).ScheduleTaskTab===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/ScheduleTaskTab.tsx')).ScheduleTaskTab).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/ScheduleTaskTabTitle.tsx')).ScheduleTaskTabTitle===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/ScheduleTaskTabTitle.tsx')).ScheduleTaskTabTitle).toBe(baseline);
  void baseline;
});
const specs=import.meta.glob([
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/schedule-task-tab.client.spec.tsx',
]);
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
