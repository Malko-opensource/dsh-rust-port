<!-- Port of packages/client/ui-schedule/src/client/SessionScheduleHover.tsx: the scheduled-task section of the Sidebar
     Session-row hover card. -->
<script module>
  /** Most task rows one hover card shows before it reports the omitted remainder. */
  export const SESSION_HOVER_TASK_LIMIT = 2;
</script>
<script>
  import { IconClockOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { formatScheduleFrequency, nextRunParts, orderScheduleRecords, taskName } from './schedule-format.js';
  import { taskNextRunAt } from '../../client-modules/packages/client/ui-schedule/src/client/task-record.js';
  import { useSessionScheduleFacts } from '../../client-modules/packages/client/ui-schedule/src/client/session-schedule-state.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/SessionScheduleMark.module.css';
  let { sessionId, useCatalog, t } = $props();
  const facts = $derived(useSessionScheduleFacts(useCatalog, sessionId));
  // Sampled once per mount: the card is a long-hover preview whose "next run" text must not drift.
  const now = Date.now();
  const ordered = $derived(facts.hasActive ? orderScheduleRecords(facts.records, now) : []);
  const shown = $derived(ordered.slice(0, SESSION_HOVER_TASK_LIMIT));
  const omitted = $derived(ordered.length - shown.length);
</script>
{#if facts.hasActive}
  <div class={css.tasks} data-session-schedule-tasks="">
    {#each shown as record (record.id)}
      {@const nextRunAt = taskNextRunAt(record)}
      {@const nextRun = nextRunParts(nextRunAt, t('time.locale'), now, t)}
      <div class={css.task} data-session-schedule-task=""><span class={css.taskIcon} aria-hidden="true"><IconClockOutlineRegular size={12} /></span><span class={css.taskBody}><span class={css.taskName}>{taskName(record)}</span><span class={css.taskTiming}>{`${formatScheduleFrequency(record, t)} · `}<time datetime={nextRunAt}>{nextRun.absolute}</time>{' '}<span class={css.taskRelative}>{nextRun.relative}</span></span></span></div>
    {/each}
    {#if omitted > 0}<div class={css.omitted}>{t('hover.more', { count: omitted })}</div>{/if}
  </div>
{/if}
