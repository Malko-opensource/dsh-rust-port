<!-- Port of packages/client/ui-schedule/src/client/ScheduleCatalogAction.tsx SessionScheduleCatalog: the current Session's
     reminder catalog in the Session header, with durable deletion. -->
<script>
  import { untrack } from 'svelte';
  import { IconClockOutlineRegular, IconTrashOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { useDismissOnOutsidePointer } from '../../primitives/hooks.svelte.js';
  import { createBodyPortal } from '../../primitives/popup-dom.svelte.js';
  import { taskNextRunAt } from '../../client-modules/packages/client/ui-schedule/src/client/task-record.js';
  import { selectSessionScheduleFacts } from '../../client-modules/packages/client/ui-schedule/src/client/session-schedule-state.js';
  import { formatScheduleFrequency, nextRunParts, orderScheduleRecords, taskName } from './schedule-format.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/ScheduleCatalogAction.module.css';
  let { sessionId, useSession, useCatalog, onDelete, onRetry, openTaskDetail, t } = $props();
  const SECOND_MS = 1_000;
  const openState = $derived(useSession(snapshot => snapshot.openState));
  const catalogState = $derived(useCatalog(value => value));
  const status = $derived(catalogState.status);
  const deleting = $derived(catalogState.deleting);
  const records = $derived(selectSessionScheduleFacts(catalogState, sessionId).records);
  const visible = $derived(openState === 'open');
  let open = $state(false);
  let now = $state(Date.now());
  const rootRef = { current: null };
  let trigger = $state(null);
  const catalogRef = { current: null };
  const uid = $props.id();
  const anchorName = `--dsh-schedule-catalog-${uid.replace(/[^\w-]/g, '')}`;
  useDismissOnOutsidePointer(rootRef, () => open, value => { open = value; }, catalogRef);
  $effect(() => {
    if (!open) return;
    return untrack(() => {
      now = Date.now();
      const timer = setInterval(() => { now = Date.now(); }, SECOND_MS);
      return () => { clearInterval(timer); };
    });
  });
  $effect(() => {
    if (visible || !open) return;
    untrack(() => { open = false; });
  });
  const rows = $derived(orderScheduleRecords(records, now));
  // The count follows the known records rather than the read state: the label goes generic only before the first read.
  const known = $derived(records.length);
  const triggerLabel = $derived(known === 0 ? t('trigger.label') : t(known === 1 ? 'trigger.one' : 'trigger.other', { count: known }));
  // One task has no list to choose from, so its entry opens the detail directly once the read settles.
  const soleTask = $derived(status === 'ready' && records.length === 1 ? records[0] : undefined);
  const expandable = $derived(soleTask === undefined || open);
  const toggleCatalog = () => {
    now = Date.now();
    open = !open;
  };
  const openTask = (id) => {
    open = false;
    openTaskDetail(id);
  };
  const onKeyDown = (event) => {
    if (event.key !== 'Escape' || !open) return;
    event.preventDefault();
    open = false;
    trigger?.focus();
  };
  const bodyPortal = createBodyPortal();
</script>
{#if visible && (records.length !== 0 || status === 'error')}
  <div bind:this={rootRef.current} class={css.root} onkeydown={onKeyDown}><button bind:this={trigger} style:anchor-name={anchorName} type="button" class={css.trigger} data-schedule-reminder-entry="" aria-expanded={expandable ? open : undefined} aria-label={triggerLabel} onclick={() => {
    if (expandable) {
      toggleCatalog();
      return;
    }
    now = Date.now();
    openTask(soleTask.id);
  }}><IconClockOutlineRegular size={16} /></button>{#if open}<ul bind:this={catalogRef.current} class={css.menu} style:position-anchor={anchorName} aria-label={t('list.aria')} onkeydown={onKeyDown} use:bodyPortal>{#if status === 'loading'}<li class={css.row} role="status">{t('list.loading')}</li>{/if}{#if status === 'error'}<li class={css.row}><span role="alert">{t('list.error')}</span><button type="button" onclick={() => { void onRetry(); }}>{t('list.retry')}</button></li>{/if}{#each rows as record (record.id)}{@const nextRunAt = taskNextRunAt(record)}{@const overdue = Date.parse(nextRunAt) <= now}{@const nextRun = nextRunParts(nextRunAt, t('time.locale'), now, t)}<li class={overdue ? `${css.row} ${css.rowTask} ${css.rowOverdue}` : `${css.row} ${css.rowTask}`}><span class={css.body}><button type="button" class={css.openButton} aria-label={t('list.open', { title: taskName(record) })} onclick={() => { openTask(record.id); }}><span class={css.title}>{taskName(record)}</span></button><span class={overdue ? `${css.metadata} ${css.metadataOverdue}` : css.metadata}><span>{formatScheduleFrequency(record, t)}</span></span><span class={overdue ? `${css.nextRun} ${css.metadataOverdue}` : css.nextRun}><span>{`${t('list.nextRun')} `}</span><time datetime={nextRunAt}>{nextRun.absolute}</time><span class={css.nextRunRelative}>{nextRun.relative}</span></span></span><button type="button" class={css.deleteButton} aria-label={t('delete.label', { title: taskName(record) })} title={t(deleting.includes(record.id) ? 'delete.pending' : 'delete.action')} disabled={deleting.includes(record.id)} onclick={() => { void onDelete(record.id); }}><IconTrashOutlineRegular size={14} /></button></li>{/each}</ul>{/if}</div>
{/if}
