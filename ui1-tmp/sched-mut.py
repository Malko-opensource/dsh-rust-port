import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import json
U=f'{FACTORY}/dsh-rust-port/app/src/experimental/shared/util-time/'
S=f'{FACTORY}/dsh-rust-port/app/src/experimental/ui-schedule/'
T='tools/ui-test/experimental/'
ut=T+'util-time.test.js'; lg=T+'client-ui-schedule-logic.test.js'; cd=T+'client-ui-schedule-cards.test.js'
pk=T+'client-ui-schedule-pickers.test.js'; dh=T+'client-ui-schedule-delivery.test.js'; tt=T+'client-ui-schedule-task-tab.test.js'
tm=T+'client-ui-schedule-task-manager.test.js'; pl=T+'client-ui-schedule-plugin.test.js'
M=[
 [ut,U+'rrule.js','const MAX_RRULE_COUNT = 1_000;','const MAX_RRULE_COUNT = 1_001;'],
 [ut,U+'duration.js','if (Math.abs(milliseconds) > MAX_SPAN_MS) {','if (Math.abs(milliseconds) > MAX_SPAN_MS + 1) {'],
 [ut,U+'instant.js','epoch >= MIN_FOUR_DIGIT_YEAR_MS && epoch <= MAX_FOUR_DIGIT_YEAR_MS','epoch >= MIN_FOUR_DIGIT_YEAR_MS && epoch < MAX_FOUR_DIGIT_YEAR_MS'],
 [ut,U+'cron.js','export const CRON_SEARCH_HORIZON_YEARS = 400;','export const CRON_SEARCH_HORIZON_YEARS = 399;'],
 [lg,S+'schedule-format.js','export function taskName(record) {\n    return record.title;','export function taskName(record) {\n    return record.prompt;'],
 [lg,S+'task-cron.js','export function cronPreview(parsed, t, locale) {','export function cronPreview(parsed, t, locale) {\n    if (parsed) return undefined;'],
 [cd,S+'SessionScheduleHover.svelte','export const SESSION_HOVER_TASK_LIMIT = 2;','export const SESSION_HOVER_TASK_LIMIT = 3;'],
 [cd,S+'ScheduleDeleteToast.svelte',"checked.count === 1 ? 'toast.cleared.one'","checked.count === 2 ? 'toast.cleared.one'"],
 [cd,S+'NewSessionLimit.svelte',"if (active) interval = seconds ?? 'error';","if (active) interval = seconds ?? 'loading';"],
 [cd,S+'SessionScheduleCatalog.svelte','const SECOND_MS = 1_000;','const SECOND_MS = 2_000;'],
 [cd,S+'ScheduleCatalogAction.svelte',"props.useAccess('schedule/list')","props.useAccess('schedule/list') || true"],
 [cd,S+'TaskMenu.svelte',"if (e.key === 'Escape') {","if (e.key === 'Esc') {"],
 [cd,S+'TaskMenu.svelte',"if (handedOver || isMobileDevice()) return;","if (handedOver) return;"],
 [cd,S+'schedule-turn.js','export function selectScheduleTasks(owner) {','export function selectScheduleTasks(owner) {\n    return [];'],
 [pk,S+'ClockPicker.svelte',"const step = event.key === 'ArrowDown' ? 1 : -1;","const step = event.key === 'ArrowDown' ? -1 : 1;"],
 [pk,S+'DatePicker.svelte','ArrowUp: -7, ArrowDown: 7','ArrowUp: -7, ArrowDown: 6'],
 [dh,S+'DeliveryHistory.svelte','limit: 20,','limit: 21,'],
 [dh,S+'SavedPrompt.svelte','clamped = node.scrollHeight > node.clientHeight;','clamped = node.scrollHeight >= node.clientHeight;'],
 [tt,S+'task-tab-target.svelte.js','if (!isNavigated) untrack(() => { bindings.dropMismatched(','if (isNavigated) untrack(() => { bindings.dropMismatched('],
 [tt,S+'ScheduleTaskTab.svelte',"bindings.forget(session, layout);","void bindings;"],
 [tt,S+'ScheduleTaskTabTitle.svelte',"props.t('detail.label')","props.t('detail.rule')"],
 [tm,S+'task-detail.svelte.js',"      tab = 'rule';\n","      tab = 'records';\n",'detail'],
 [tm,S+'TaskManagerPage.svelte',"statusFilter = 'all'; selectedId = task.id;","statusFilter = 'active'; selectedId = task.id;",'creat'],
 [tm,S+'TaskManagerPage.svelte',"const endedCount = $derived(records.filter(record => record.status === 'ended').length);","const endedCount = $derived(records.filter(record => record.status !== 'active').length);",'clear|ended|inactive'],
 [tm,S+'TaskDetailView.svelte',"const runHeld = $derived(busy || dirty || executionActive || targetArchived || !props.authoritative);","const runHeld = $derived(busy || dirty || executionActive || !props.authoritative);",'Run|run|archived'],
 [tm,S+'TaskDetailView.svelte',"if (busy) return;\n    actionPending = 'toggle';","actionPending = 'toggle';",'pause|resume|Pause|Resume|toggle'],
 [tm,S+'TaskEditorFields.svelte',"seconds={draft.frequency !== 'daily'}","seconds={true}",'picker|clock|Run time|daily'],
 [tm,S+'TaskEditorFields.svelte',"[...draft.weekdays, day].sort()","[...draft.weekdays, day]",'weekday|Weekday'],
 [tm,S+'RuleStepper.svelte',"if (event.target.value === '' || !Number.isSafeInteger(next)) return;","if (event.target.value === '') return;",'interval|Interval|stepper|day of the month'],
 [tm,S+'RuleZoneRow.svelte',"if (!searching) return item;","return item;",'zone|Zone'],
 [tm,S+'task-editor-draft.js',"if (draft.title.trim().length > 120)","if (draft.title.trim().length > 121)"],
 [tm,S+'ScheduleRecommendations.svelte',"onUse(t(`recommend.${id}.prompt`));","onUse(t(`recommend.${id}.title`));",'recommend'],
 [tm,S+'relative-clock.svelte.js',"now = Math.max(Date.now(), wake);","now = Date.now();",'Run now|interval'],
 [pl,S+'register.js',"order: -5,","order: -4,"],
 [pl,S+'register.js',"if (code === 'not_future') return 'host.notFuture';","if (code === 'not_future') return 'host.invalidRule';"],
]
json.dump(M,open(f'{FACTORY}/dsh-rust-port-checks/ui1-tmp/sched-mut.json','w'))
bad=[]
for m in M:
    src=open(m[1]).read()
    if src.count(m[2])!=1: bad.append((m[1].split('/')[-1],m[2][:50],src.count(m[2])))
print(len(M),'mutations; bad:',bad)
