<!-- Port of ReviewNavCount in client-ui-forge/src/client/review-page/ReviewNav.tsx: how many change requests ask for a review. -->
<script module>
  /** Largest count the row spells out; larger counts show as this number followed by `+`. */
  const MAX_SHOWN = 99;
</script>
<script>
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  // `useCount(selector)` is the count stream's hook, bound by the renderer from `hooks.count`.
  let { useCount, wide, t } = $props();
  const count = $derived(useCount((snapshot) => snapshot.state));
</script>
{#if count !== null && count !== 0}<span class={css.navCount} data-wide={wide ? '' : undefined}><span aria-hidden="true">{count > MAX_SHOWN ? `${MAX_SHOWN}+` : count}</span><span class={css.visuallyHidden}>{t('reviewPage.countAria', { count })}</span></span>{/if}
