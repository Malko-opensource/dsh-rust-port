<!-- Port of RuleWeekdayRow from packages/client/ui-schedule/src/client/TaskRuleControls.tsx: the weekly rule's Weekday
     row, one pill per weekday, named by the row's label and toggled in the rule the caller is editing. -->
<script module>
  const WEEKDAYS = [1, 2, 3, 4, 5, 6, 7];
  const WEEKDAY_LABELS = {
    1: 'frequency.weekday.1', 2: 'frequency.weekday.2', 3: 'frequency.weekday.3', 4: 'frequency.weekday.4',
    5: 'frequency.weekday.5', 6: 'frequency.weekday.6', 7: 'frequency.weekday.7',
  };
</script>
<script>
  import clsx from 'clsx';
  import Pill from '../../primitives/Pill.svelte';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { weekdays, disabled, t, rowId, onToggle } = $props();
</script>
<div class={css.ruleRow}><span class={css.ruleLabel} id={rowId('weekday')}>{t('rule.weekday')}</span><div class={clsx(css.ruleWeekdays, css.ruleControl)} role="group" aria-labelledby={rowId('weekday')}>{#each WEEKDAYS as weekday (weekday)}{@const selected = weekdays.includes(weekday)}<Pill className={css.ruleControl} active={selected} {disabled} aria-pressed={selected} aria-label={t('rule.weekdayOption', { weekday: t(WEEKDAY_LABELS[weekday]) })} onClick={() => { onToggle(weekday); }}>{t(WEEKDAY_LABELS[weekday])}</Pill>{/each}</div></div>
