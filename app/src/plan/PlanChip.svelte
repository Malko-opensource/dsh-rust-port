<!-- Port of PlanChip (packages/client/ui-plan/src/client/PlanModeControl.tsx:20-70 @ 841f76d): the single
     `conversation.input.plan` seat. Plan-mode status over the host-computed `plan` projection. The chip renders only
     while the effective target is plan mode (`pending ? !active : active` — a folded host value, not client optimism)
     and executes /plan off. -->
<script>
  import {onDestroy} from 'svelte';
  import {IconCloseCircleFillRegular, IconPlanOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-plan/src/client/PlanModeControl.module.css';

  let {useProjection, locked, exitPlanMode, t} = $props();
  const plan = $derived(useProjection('plan'));
  let leaving = $state(false);
  let error = $state(null);
  let alive = true;
  onDestroy(() => { alive = false; });

  const target = $derived(plan === undefined ? false : plan.pending ? !plan.active : plan.active);

  function off() {
    // No leaving/locked guard: both disable the button, so no click arrives.
    leaving = true;
    error = null;
    void exitPlanMode().then((failure) => {
      if (!alive) return;
      leaving = false;
      error = failure;
    }, (reason) => {
      if (!alive) return;
      leaving = false;
      error = reason instanceof Error ? reason.message : String(reason);
    });
  }
</script>

{#if target}<span class={css.wrap}><button type="button" class={css.chip} aria-label={t('chip.on.aria')} title={t('chip.on.title')}
  disabled={locked || leaving} onclick={off}><span class={css.glyph} aria-hidden="true"><IconPlanOutlineRegular className={css.restGlyph}
  size={14} /><IconCloseCircleFillRegular className={css.hoverGlyph} size={14} /></span>{t('chip.label')}</button>{#if error !== null}<span
  class={css.error} role="status" title={error}>{t('chip.exitFailed')}</span>{/if}</span>{/if}
