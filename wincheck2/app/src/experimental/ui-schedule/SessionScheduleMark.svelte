<!-- Port of packages/client/ui-schedule/src/client/SessionScheduleMark.tsx: one Session's active scheduled-task clock
     mark in the Sidebar Session row's leading cell. -->
<script>
  import { IconClockOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { useSessionScheduleFacts } from '../../client-modules/packages/client/ui-schedule/src/client/session-schedule-state.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/SessionScheduleMark.module.css';
  let { sessionId, useCatalog, t } = $props();
  const facts = $derived(useSessionScheduleFacts(useCatalog, sessionId));
</script>
{#if facts.hasActive}
  <!-- A press on the mark must not activate the Session through the row's own click target. -->
  <span class={css.mark} data-session-schedule-mark="" onclick={(event) => { event.stopPropagation(); }}><IconClockOutlineRegular size={14} /><span class={css.visuallyHidden}>{t('mark.aria', { count: facts.records.length })}</span></span>
{/if}
