<!-- Port of ViewedProgress in client-ui-forge/src/client/ReviewControls.tsx: how many shown files the reader marked viewed. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewControls.module.css';
  let { viewed, total, t } = $props();
  /** Radius of the progress ring, inside its 14px box with a 2px stroke. */
  const RING_RADIUS = 5.5;
  const counts = $derived({ viewed: String(viewed), total: String(total) });
  const label = $derived(t('viewed.progress', counts));
  const circumference = 2 * Math.PI * RING_RADIUS;
</script>
{#if total !== 0}<span class={css.progress} role="progressbar" aria-label={t('viewed.progressAria')} aria-valuemin={0} aria-valuemax={total} aria-valuenow={viewed} aria-valuetext={label} data-forge-viewed-progress={`${viewed}/${total}`}><svg class={css.ring} viewBox="0 0 14 14" aria-hidden="true"><circle class={css.ringTrack} cx="7" cy="7" r={RING_RADIUS} /><circle class={css.ringFill} cx="7" cy="7" r={RING_RADIUS} stroke-dasharray={`${(viewed / total) * circumference} ${circumference}`} /></svg><span class={css.progressForm} data-forge-progress="full">{label}</span><span class={css.progressForm} data-forge-progress="compact">{t('viewed.count', counts)}</span></span>{/if}
