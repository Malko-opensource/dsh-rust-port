<!-- Port of RuleStepper from packages/client/ui-schedule/src/client/TaskRuleControls.tsx: one whole-number stepper of the
     task rule form, such as the repeat interval or the day of the month. Values clamp to the field's bounds, and an
     emptied or fractional input stages nothing, so the staged rule stays valid on every edit. -->
<script>
  import clsx from 'clsx';
  import { IconChevronDownOutlineRegular, IconChevronUpOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { controlled, valueAttribute } from './controlled.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { id, min, max, value, disabled, increaseLabel, decreaseLabel, onChange } = $props();
  const clamp = next => Math.min(max, Math.max(min, next));
  const report = (event) => {
    const next = Number(event.target.value);
    if (event.target.value === '' || !Number.isSafeInteger(next)) return;
    onChange(clamp(next));
  };
</script>
<span class={css.ruleIntervalStepper} style:--interval-digits={String(value).length}><input {id} class={clsx(css.ruleInput, css.ruleControl, css.ruleIntervalInput)} type="number" {min} {max} step={1} {disabled} {value} {@attach controlled(() => value, report)} {@attach valueAttribute(() => value)} /><span class={css.ruleIntervalArrows}><button type="button" class={css.ruleIntervalArrow} aria-label={increaseLabel} disabled={disabled || value >= max} onclick={() => { onChange(clamp(value + 1)); }}><IconChevronUpOutlineRegular size={9} /></button><button type="button" class={css.ruleIntervalArrow} aria-label={decreaseLabel} disabled={disabled || value <= min} onclick={() => { onChange(clamp(value - 1)); }}><IconChevronDownOutlineRegular size={9} /></button></span></span>
