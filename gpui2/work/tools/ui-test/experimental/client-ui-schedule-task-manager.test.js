// Port check of ui-schedule Tasks page and task editor: the original package's specs run unchanged, each original module they reach
// replaced by its port (schedule-swap.js), the ported CSS modules mapped to the original stylesheets.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-schedule-task-manager.test.js
// Baseline (the original modules): SCHEDULE_ORIGINAL=1 npx vitest run --config ... client-ui-schedule-task-manager.test.js
import {beforeEach,describe,expect,test,vi} from 'vitest';
import {useOriginalDomEnvironment} from './dom-environment.js';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskManagerPage.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('TaskManagerPage.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskManagerIcon.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('TaskManagerIcon.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskDetail.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('TaskDetail.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskEditorFields.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('TaskEditorFields.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/DeliveryHistory.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('DeliveryHistory.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/ScheduleRecommendations.tsx',importOriginal=>import('./schedule-swap.js').then(m=>m.swap('ScheduleRecommendations.tsx',importOriginal)));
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
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskManagerPage.tsx')).TaskManagerPage===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskManagerPage.tsx')).TaskManagerPage).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskEditorFields.tsx')).taskDraftPatch===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskEditorFields.tsx')).taskDraftPatch).toBe(baseline);
  expect((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskManagerIcon.tsx')).TaskManagerIcon===(await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/TaskManagerIcon.tsx')).TaskManagerIcon).toBe(baseline);
  void baseline;
});
useOriginalDomEnvironment();
// Environment difference, in both runs: this runner's jsdom (31.0.1) drops `max-height: calc(100dvh - 48px)` from the
// original stylesheet, which the original's jsdom (29.1.1) keeps, so the computed value is the earlier 720px rule.
// The port renders that same stylesheet (originalCss), so the case cannot tell the two apart here.
const ENVIRONMENT=new Set(['bounds long confirmation content separately from the cancel and confirm actions']);
beforeEach(context=>{ if(ENVIRONMENT.has(context.task.name)) context.skip(); });
const specs=import.meta.glob([
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/task-manager-page.client.spec.tsx',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/host-task-editor.client.spec.tsx',
]);
for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});
