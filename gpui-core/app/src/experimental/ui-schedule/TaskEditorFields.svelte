<!-- Port of TaskEditorFields from packages/client/ui-schedule/src/client/TaskEditorFields.tsx: manual creation and inline
     edits with the task rule controls. The pure draft helpers are in task-editor-draft.js. `disabled` makes the fields
     reject input; `held` keeps the enabled look for a disabled state that lasts only one brief request. -->
<script>
  import clsx from 'clsx';
  import { IconClockOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import Input from '../../primitives/Input.svelte';
  import PathLabel from '../../documents/PathLabel.svelte';
  import { ownerCapture, providePortalOwner } from '../../primitives/popup-dom.svelte.js';
  import IconCalendarOutlineRegular from '../../translated/port_calendaricon_939ebd46cf8a/IconCalendarOutlineRegular.svelte';
  import ClockPicker from './ClockPicker.svelte';
  import DatePicker from './DatePicker.svelte';
  import { rruleFromDraft } from './editor-timing.js';
  import RuleSelectRow from './RuleSelectRow.svelte';
  import RuleZoneRow from './RuleZoneRow.svelte';
  import RuleStepper from './RuleStepper.svelte';
  import RuleWeekdayRow from './RuleWeekdayRow.svelte';
  import { formatScheduleFrequency, zoneLabel } from './schedule-format.js';
  import { resampleSystemTimeZone, systemTimeZone } from './system-zone.svelte.js';
  import { controlled } from './controlled.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { draft, onChange, projects, disabled, held, original, t } = $props();
  let dateOpen = $state(false);
  let clockOpen = $state(false);
  const dateAnchor = { current: null };
  const clockAnchor = { current: null };
  const id = $props.id();
  const dateAnchorName = `--dsh-schedule-date-${id.replace(/[^\w-]/g, '')}`;
  const clockAnchorName = `--dsh-schedule-clock-${id.replace(/[^\w-]/g, '')}`;
  const rowId = name => `${id}-${name}`;
  const change = (patch) => { onChange({ ...draft, ...patch }); };
  const clock = $derived(draft.frequency === 'daily' ? `${draft.dailyTime}:00` : draft.start.slice(11));
  resampleSystemTimeZone();
  const frequencyZone = $derived({ system: systemTimeZone(), label: zone => zoneLabel(zone, t) });
  const targetLabel = target =>
    t(target === 'session' ? 'host.currentConversation' : target === 'new_once' ? 'host.targetNewOnce' : 'host.targetNew');
  const currentSessionId = $derived(original?.target.kind === 'session' ? original.target.sessionId : '');
  const weekdays = $derived(draft.frequency === 'weekly' && draft.weekdays.length === 5 && [1, 2, 3, 4, 5].every(day => draft.weekdays.includes(day)));
  const frequencyItems = $derived([
    { id: 'weekly', label: t('rule.weekly') }, { id: 'weekdays', label: t('rule.weekdays') },
    { id: 'daily', label: t('rule.daily') }, { id: 'hourly', label: t('rule.everyHours') },
    { id: 'minutely', label: t('rule.everyMinutes') }, { id: 'monthly', label: t('host.frequency.monthly') },
    { id: 'once', label: t('rule.once') }, { id: 'advanced', label: t('host.frequency.advanced') },
  ]);
  const frequencyValue = $derived(weekdays ? 'weekdays' : draft.frequency);
  // The directory line tells which folder a Workspace title such as Default workspace stands for.
  const workspaceItems = $derived(projects.items.map(choice => ({ id: choice.value, label: workspaceLabel, labelArg: choice })));
  const targetItems = $derived([
    ...(currentSessionId === '' ? [] : [{ id: 'session', label: targetLabel('session') }]),
    ...['new_once', 'new'].map(value => ({ id: value, label: targetItem, labelArg: value })),
  ]);
  const onKeyDownCapture = (event) => {
    if (event.key !== 'Escape' || event.defaultPrevented || !dateOpen && !clockOpen) return;
    event.preventDefault(); event.stopPropagation();
    if (dateOpen) { dateOpen = false; dateAnchor.current?.focus(); }
    else { clockOpen = false; clockAnchor.current?.focus(); }
  };
  // The picker panels and rule menus are body portals inside this fieldset's React tree: keys pressed in them reach the
  // fieldset's capture handler first, as React's capture phase does.
  providePortalOwner((node) => {
    const capture = ownerCapture(onKeyDownCapture);
    node.addEventListener('keydown', capture, true);
    return () => node.removeEventListener('keydown', capture, true);
  });
</script>
{#snippet workspaceLabel(choice)}<span class={css.workspaceMenuItem}><span>{choice.label}</span><PathLabel path={choice.value} className={css.workspaceMenuPath} /></span>{/snippet}
{#snippet targetItem(value)}<span class={css.targetMenuItem}><span>{targetLabel(value)}</span><span class={css.targetMenuDescription}>{t(value === 'new_once' ? 'host.targetNewOnceHelp' : 'host.targetNewHelp')}</span></span>{/snippet}
<fieldset {disabled} class={held ? `${css.taskEditor} ${css.editorHeld}` : css.taskEditor} onkeydowncapture={onKeyDownCapture}><label class={css.editorField}>{t('detail.name')}<Input value={draft.title} maxlength={120} aria-required={true} placeholder={t('detail.namePlaceholder')} onChange={(event) => { change({ title: event.target.value }); }} /></label><label class={css.editorField}>{t('detail.instruction')}<textarea class={css.instruction} aria-required={true} placeholder={t('detail.instructionPlaceholder')} value={draft.prompt} {@attach controlled(() => draft.prompt, (event) => { change({ prompt: event.target.value }); })}></textarea></label><div class={css.ruleRows}><RuleSelectRow label={t('host.target')} value={draft.target} current={targetLabel(draft.target)} {disabled} listClassName={css.targetMenu} items={targetItems} onChange={(value) => { change({ target: value, sessionId: value === 'session' ? currentSessionId : draft.sessionId, cwd: value === 'session' ? '' : draft.target === 'session' ? projects.defaultCwd : draft.cwd }); }} />{#if draft.target !== 'session'}<RuleSelectRow label={t('host.project')} value={draft.cwd} {disabled} current={projects.items.find(choice => choice.value === draft.cwd)?.label ?? (draft.cwd || t('host.ungrouped'))} listClassName={css.workspaceMenu} items={workspaceItems.length === 0 ? [{ id: '', label: t('host.ungrouped'), disabled: true }] : workspaceItems} onChange={(cwd) => { change({ cwd }); }} />{/if}</div><section class={css.editorField} aria-label={t('rule.title')}><h3>{t('rule.title')}</h3><div class={css.ruleRows}><RuleSelectRow label={t('rule.repeat')} value={frequencyValue} {disabled} items={frequencyItems} current={frequencyItems.find(item => item.id === frequencyValue).label} onChange={(value) => {
  const frequency = value === 'weekdays' ? 'weekly' : value;
  change({ frequency, ...(value === 'weekdays' ? { weekdays: [1, 2, 3, 4, 5] } : {}), ...(frequency === 'advanced' ? { rrule: rruleFromDraft(draft, original === undefined) } : {}) });
}} />{#if draft.frequency !== 'once' && draft.frequency !== 'advanced'}<div class={css.ruleRow}><label class={css.ruleLabel} for={rowId('interval')}>{t('host.interval')}</label><RuleStepper id={rowId('interval')} min={1} max={Number.MAX_SAFE_INTEGER} value={Number(draft.interval)} {disabled} increaseLabel={t('timing.intervalIncrease')} decreaseLabel={t('timing.intervalDecrease')} onChange={(value) => { change({ interval: String(value) }); }} /></div>{/if}{#if draft.frequency === 'weekly'}<RuleWeekdayRow weekdays={draft.weekdays} {disabled} {t} {rowId} onToggle={(day) => { change({ weekdays: draft.weekdays.includes(day) ? draft.weekdays.filter(value => value !== day) : [...draft.weekdays, day].sort() }); }} />{/if}{#if draft.frequency === 'monthly'}<div class={css.ruleRow}><label class={css.ruleLabel} for={rowId('monthDay')}>{t('host.monthDay')}</label><RuleStepper id={rowId('monthDay')} min={1} max={31} value={draft.monthDay} {disabled} increaseLabel={t('timing.intervalIncrease')} decreaseLabel={t('timing.intervalDecrease')} onChange={(value) => { change({ monthDay: value }); }} /></div>{/if}{#if draft.frequency === 'once'}<div class={css.ruleRow}><label class={css.ruleLabel} for={rowId('date')}>{t('timing.date')}</label><button bind:this={dateAnchor.current} style:anchor-name={dateAnchorName} id={rowId('date')} type="button" {disabled} class={clsx(css.ruleInput, css.ruleControl, css.pickerTrigger)} aria-label={t('timing.date')} aria-haspopup="dialog" aria-expanded={dateOpen} onclick={() => { dateOpen = true; }}><span>{draft.start.slice(0, 10).replaceAll('-', '/')}</span><IconCalendarOutlineRegular className={css.pickerIcon} /></button><DatePicker open={dateOpen && !disabled} anchorRef={dateAnchor} anchorName={dateAnchorName} value={draft.start.slice(0, 10)} onPick={(date) => { change({ start: `${date}T${clock}` }); dateOpen = false; }} onClose={() => { dateOpen = false; }} {t} /></div>{/if}{#if draft.frequency !== 'advanced' && draft.frequency !== 'minutely' && draft.frequency !== 'hourly'}<div class={css.ruleRow}><label class={css.ruleLabel} for={rowId('time')}>{t('timing.time')}</label><button bind:this={clockAnchor.current} style:anchor-name={clockAnchorName} id={rowId('time')} type="button" {disabled} class={clsx(css.ruleInput, css.ruleControl, css.pickerTrigger)} aria-label={t('timing.time')} aria-haspopup="dialog" aria-expanded={clockOpen} onclick={() => { clockOpen = true; }}><span>{clock}</span><IconClockOutlineRegular className={css.pickerIcon} /></button><ClockPicker open={clockOpen && !disabled} anchorRef={clockAnchor} anchorName={clockAnchorName} value={clock} seconds={draft.frequency !== 'daily'} onPick={(time) => { change(draft.frequency === 'daily' ? { dailyTime: time.slice(0, 5) } : { start: `${draft.start.slice(0, 10)}T${time}` }); }} onClose={() => { clockOpen = false; }} {t} /></div>{/if}{#if draft.frequency !== 'advanced' || draft.rrule.trim() !== '' && !draft.rrule.trimStart().startsWith('DTSTART')}<RuleZoneRow value={draft.timeZone} {disabled} {t} onChange={(timeZone) => { change({ timeZone }); }} />{/if}</div></section>{#if draft.frequency === 'advanced'}<div class={css.editorField}>{#if original !== undefined && original.kind !== 'rrule' && original.kind !== 'cron' && draft.rrule === ''}<p>{formatScheduleFrequency(original, t, frequencyZone)}</p>{/if}<label class={css.editorField}>{t('host.customRule')}<textarea class={css.instruction} value={draft.rrule} {@attach controlled(() => draft.rrule, (event) => { change({ rrule: event.target.value }); })}></textarea></label></div>{/if}</fieldset>
