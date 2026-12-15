<!-- Port of PlanCards (packages/client/ui-plan/src/client/PlanCard.tsx:45-63 @ 841f76d): the `conversation.chat.turnTail`
     entry. Renders the completed Turn's submitted plans in invocation order: keyboard-accessible plan cards, or nothing
     for a Turn without plans. -->
<script>
  import FileTypeIcon from '../primitives/FileTypeIcon.svelte';
  import css from '../ported/packages/client/ui-plan/src/client/PlanPreview.module.css';

  let {turn, usePlans, openPlan, t} = $props();
  const plans = $derived(usePlans(String(turn.turn)));
</script>

{#if plans !== undefined && plans.length !== 0}<div class={css.cards} data-plan-artifacts="true">{#each plans as plan (plan.callId)}<button
  type="button" class={css.card} data-plan-card={plan.callId} aria-label={t('preview.openNamed', {title:plan.title})}
  onclick={() => { openPlan(plan.callId); }}><span class={css.cardIcon}><FileTypeIcon kind="markdown" size={20} /></span><span
  class={css.cardDetails}><span class={css.cardTitle}>{plan.title}</span><span class={css.cardDescription}>{t('preview.document')}</span></span><span
  class={css.cardOpen}>{t('preview.action')}</span></button>{/each}</div>{/if}
