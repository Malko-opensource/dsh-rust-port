import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys
O="../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/"
T="../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/tests/"
CSS=["ClockPicker","DatePicker","PickerPopover","ScheduleCatalogAction","ScheduleCreateCard","ScheduleTurnCard","SessionScheduleMark","TaskManagerPage","TaskMenu"]
LOGIC=['editor-store.ts','schedule-format.ts','schedule-create-card.ts','schedule-turn.ts','task-cron.ts','editor-timing.ts','catalog-source.ts','clear-ended.ts','definition.ts','session-link.ts','session-schedule-state.ts','task-record.ts','task-tab-bindings.ts']
def gen(name, title, comps, specs, reach, factory='swap'):
    L=[]
    L.append(f"// Port check of ui-schedule {title}: the original package's specs run unchanged, each original module they reach")
    L.append("// replaced by its port (schedule-swap.js), the ported CSS modules mapped to the original stylesheets.")
    L.append(f"// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/{name}")
    L.append(f"// Baseline (the original modules): SCHEDULE_ORIGINAL=1 npx vitest run --config ... {name}")
    L.append("import {describe,expect,test,vi} from 'vitest';")
    for m in comps+LOGIC:
        L.append(f"vi.mock('{O}{m}',importOriginal=>import('./schedule-swap.js').then(m=>m.{factory}('{m}',importOriginal)));")
    for c in CSS:
        L.append(f"vi.mock('../../../app/src/ported/packages/client/ui-schedule/src/client/{c}.module.css',()=>import('./schedule-swap.js').then(m=>m.originalCss('{c}.module.css')));")
    L.append("vi.mock('../../../app/src/ported/packages/client/ui-primitives/src/client/focus.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.focus(importOriginal)));")
    L.append("vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./schedule-swap.js').then(m=>m.testing(importOriginal)));")
    L.append("const baseline=process.env.SCHEDULE_ORIGINAL==='1';")
    L.append("test('the specs reach the ports',async()=>{")
    for mod,exp in reach:
        L.append(f"  expect((await import('{O}{mod}')).{exp}===(await vi.importActual('{O}{mod}')).{exp}).toBe(baseline);")
    L.append("  void baseline;")
    L.append("});")
    L.append("const specs=import.meta.glob([")
    for s in specs: L.append(f"  '{T}{s}',")
    L.append("]);")
    L.append("for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});")
    open(f"{FACTORY}/dsh-rust-port/tools/ui-test/experimental/{name}","w").write("\n".join(L)+"\n")

gen("client-ui-schedule-cards.test.js","session marks, delete toast, new-session limit, chat cards, catalog action and task menu",
 ['SessionScheduleMark.tsx','SessionScheduleHover.tsx','DeleteToast.tsx','NewSessionLimit.tsx','ScheduleCreateCard.tsx','ScheduleTurnCard.tsx','ScheduleCatalogAction.tsx','TaskMenu.tsx'],
 ['session-schedule-mark.client.spec.tsx','session-schedule-hover.client.spec.tsx','session-schedule-shared.client.spec.tsx','delete-toast.client.spec.tsx','new-session-limit.client.spec.tsx','schedule-create-card.client.spec.tsx','schedule-turn-card.client.spec.tsx','schedule-catalog-action.client.spec.tsx','task-menu.client.spec.tsx'],
 [('SessionScheduleMark.tsx','SessionScheduleMark'),('ScheduleTurnCard.tsx','ScheduleTurnCard'),('ScheduleCatalogAction.tsx','ScheduleCatalogAction'),('TaskMenu.tsx','TaskMenu'),('schedule-format.ts','taskName')])
gen("client-ui-schedule-pickers.test.js","timing pickers",
 ['ClockPicker.tsx','DatePicker.tsx','PickerPopover.tsx'],
 ['timing-pickers.client.spec.tsx'],
 [('ClockPicker.tsx','ClockPicker'),('DatePicker.tsx','DatePicker')])

gen("client-ui-schedule-delivery.test.js","delivery history",
 ['DeliveryHistory.tsx'],
 ['delivery-history.client.spec.tsx'],
 [('DeliveryHistory.tsx','DeliveryHistory')])
gen("client-ui-schedule-task-tab.test.js","task tab body and chip",
 ['ScheduleTaskTab.tsx','ScheduleTaskTabTitle.tsx','TaskDetail.tsx','TaskEditorFields.tsx','DeliveryHistory.tsx'],
 ['schedule-task-tab.client.spec.tsx'],
 [('ScheduleTaskTab.tsx','ScheduleTaskTab'),('ScheduleTaskTabTitle.tsx','ScheduleTaskTabTitle')])
gen("client-ui-schedule-task-manager.test.js","Tasks page and task editor",
 ['TaskManagerPage.tsx','TaskManagerIcon.tsx','TaskDetail.tsx','TaskEditorFields.tsx','DeliveryHistory.tsx','ScheduleRecommendations.tsx'],
 ['task-manager-page.client.spec.tsx','host-task-editor.client.spec.tsx'],
 [('TaskManagerPage.tsx','TaskManagerPage'),('TaskEditorFields.tsx','taskDraftPatch'),('TaskManagerIcon.tsx','TaskManagerIcon')])

gen("client-ui-schedule-plugin.test.js","plugin entry (the browser plugin's services, slots and faces)",
 ['index.ts','DeleteToast.tsx','ScheduleTaskTab.tsx','ScheduleTaskTabTitle.tsx','ScheduleCatalogAction.tsx','SessionScheduleHover.tsx','SessionScheduleMark.tsx','ScheduleTurnCard.tsx','locales.ts','task-manager-locales.ts'],
 ['browser-plugin.client.spec.ts'],
 [('index.ts','apply'),('ScheduleTaskTab.tsx','ScheduleTaskTab')], factory='swapPlugin')
