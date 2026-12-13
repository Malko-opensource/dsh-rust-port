<!-- Port of JobsRunningIndicator (packages/client/ui-jobs/src/client/JobsSection.tsx @ 841f76d): shows on the panel
     toggle that the Session's background jobs run while the panel does not show them, and keeps the Session's roster
     stream open itself, as the toggle stays mounted while the section does not. -->
<script>
  import { NO_JOBS, isLive } from './jobs.js';
  import css from '../ported/packages/client/ui-jobs/src/client/JobsSection.module.css';
  let { sessionId, panelShown, useJobs, watchRows, t } = $props();
  const running = $derived(useJobs(state => (state.rows[sessionId] ?? NO_JOBS).filter(isLive).length));
  $effect(() => watchRows(sessionId));
</script>
{#if !panelShown && running !== 0}<span class={css.runningIndicator} data-jobs-running=""><span class={css.visuallyHidden}>{t('indicator.running', { count: running })}</span></span>{/if}
