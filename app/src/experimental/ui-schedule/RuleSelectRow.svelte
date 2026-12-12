<!-- Port of RuleSelectRow from packages/client/ui-schedule/src/client/RuleSelectRow.tsx: a labelled menu row using the
     task detail's trigger, portal, and keyboard behavior. `header` is a snippet; item labels are text or snippets. -->
<script>
  import clsx from 'clsx';
  import { IconChevronDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import TaskMenu from './TaskMenu.svelte';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { label, value, current, items, disabled, onChange, onDismiss, header, listClassName } = $props();
  let open = $state(false);
  const close = () => { open = false; onDismiss?.(); };
</script>
{#snippet anchor()}<button type="button" class={css.ruleValue} {disabled} aria-haspopup="menu" aria-expanded={open && !disabled} onclick={() => { if (open) close(); else open = true; }}><span class={css.ruleLabel}>{label}</span>{' '}<span class={clsx(css.ruleValueFace, css.ruleControl)}><span class={css.ruleCurrent}>{current}</span><IconChevronDownOutlineRegular /></span></button>{/snippet}
<TaskMenu className={css.ruleRowMenu} open={open && !disabled} onClose={close} {items} selectedId={value} align="end" portal {header} {listClassName} onSelect={(id) => { close(); onChange(id); }} {anchor} />
