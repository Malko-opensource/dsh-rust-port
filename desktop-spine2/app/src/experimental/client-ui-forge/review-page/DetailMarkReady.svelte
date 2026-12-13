<!-- Port of MarkReady in client-ui-forge/src/client/review-page/ReviewDetail.tsx: the ready-for-review action of a draft. -->
<script>
  import Button from '../../../primitives/Button.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { frame, actions, t } = $props();
  // One request at a time: the action stays disabled until the previous one settles.
  let busy = $state(false);
</script>
{#if actions.markReady !== undefined}<div class={css.primary}><Button size="sm" variant="outline" className={css.readyAction} disabled={busy} onClick={() => {
  busy = true;
  void actions.markReady(frame).finally(() => { busy = false; });
}}>{t('change.markReady')}</Button></div>{/if}
