<!-- Port of DeliveryHistory from packages/client/ui-schedule/src/client/DeliveryHistory.tsx: immutable saved deliveries
     of the selected task, read in lazy pages; the parent keys this view by task. Refreshes supersede pending older
     pages, and unmount ignores both late outcomes. -->
<script>
  import { untrack } from 'svelte';
  import {
    IconClockOutlineRegular, IconInfoOutlineRegular, IconWarningOutlineRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import Button from '../../primitives/Button.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import SavedPrompt from './SavedPrompt.svelte';
  import { formatScheduleNextRun } from './schedule-format.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { id, latestMessageId, timeZone, loadHistory, onOpenSession, sessionTitles, availableSessionIds, t } = $props();
  let page = $state.raw(undefined);
  let loading = $state(true);
  let failure = $state.raw(undefined);
  let retentionOpen = $state(false);
  const retentionId = $props.id();
  const request = { epoch: 0, pending: false };
  // The original's load callback changes with the task and the Remote callback; the effect below reloads on those and
  // on a new latest receipt.
  const taskId = $derived(id);
  const reader = $derived(loadHistory);
  const latest = $derived(latestMessageId);
  const load = async (before) => {
    if (request.pending) return;
    request.pending = true;
    const epoch = ++request.epoch;
    loading = true;
    failure = undefined;
    let result;
    try {
      result = await reader({ id: taskId, limit: 20, ...(before === undefined ? {} : { before }) });
    } catch (_error) {
      // Transport exceptions use the same localized retry as Remote failures.
      if (epoch !== request.epoch) return;
      request.pending = false;
      loading = false;
      failure = { key: 'delivery.error', before };
      return;
    }
    if (epoch !== request.epoch) return;
    request.pending = false;
    loading = false;
    if (!result.ok) {
      failure = { key: 'delivery.error', before };
    } else if ('code' in result.value) {
      failure = { key: result.value.code === 'schedule_not_found' ? 'delivery.notFound' : 'delivery.cursorError', before: undefined };
    } else {
      const next = result.value;
      const previous = page;
      if (before === undefined || previous === undefined) page = next;
      else {
        const seen = new Set(previous.records.map(record => record.messageId));
        const records = [...previous.records];
        for (const record of next.records) {
          if (!seen.has(record.messageId)) {
            seen.add(record.messageId);
            records.push(record);
          }
        }
        page = { ...next, records };
      }
    }
  };
  $effect(() => {
    void taskId; void reader; void latest;
    untrack(() => { void load(); });
    return () => { request.epoch++; request.pending = false; };
  });
  const formatOccurrence = value => formatScheduleNextRun(value, t('time.locale'), timeZone);
  const hasRecords = $derived(page !== undefined && page.records.length > 0);
</script>
{#snippet retry(compact)}<Button variant="outline" size={compact ? 'sm' : undefined} className={compact ? undefined : css.emptyAction} onClick={() => { void load(failure.before); }}>{t(failure.key === 'delivery.cursorError' ? 'delivery.refresh' : 'delivery.retry')}</Button>{/snippet}
<div class={css.deliveryHistory} aria-busy={loading}><div class={css.detailScroll}>{#if loading && !hasRecords}<div class={css.empty} role="status" aria-label={t('delivery.loading')}><StateDot state="ongoing" /></div>{/if}<!-- The compact form concerns records already on screen; a failure with nothing loaded centers itself in the panel. -->{#if failure !== undefined}{#if hasRecords}<div class={css.notice}><p role="alert">{t(failure.key)}</p>{@render retry(true)}</div>{:else}<div class={css.empty}><IconWarningOutlineRegular size={24} className={css.emptyGlyph} /><p role="alert" class={css.emptyTitle}>{t(failure.key)}</p>{@render retry(false)}</div>{/if}{/if}{#if !loading && failure === undefined && page?.records.length === 0}<div class={css.empty} role="status"><IconClockOutlineRegular size={24} className={css.emptyGlyph} /><h3>{t('delivery.empty')}</h3></div>{/if}{#each page?.records ?? [] as record (record.messageId)}<section class={css.delivery} aria-label={t('delivery.label')}><IconClockOutlineRegular className={css.deliveryGlyph} /><div class={css.deliveryBody}><div class={css.deliveryHead}><time class={css.deliveryTime} datetime={record.scheduledAt}>{formatOccurrence(record.scheduledAt)}</time><Button size="sm" disabled={!availableSessionIds.includes(record.targetSessionId)} onClick={() => { onOpenSession(record.targetSessionId); }}>{sessionTitles[record.targetSessionId] ?? t('host.openDeliverySession')}</Button></div>{#if record.prompt !== undefined}<SavedPrompt prompt={record.prompt} {t} />{/if}</div></section>{/each}{#if page?.nextBefore !== undefined && failure === undefined}<Button variant="outline" disabled={loading} onClick={() => { void load(page.nextBefore); }}>{t('delivery.loadMore')}</Button>{/if}</div>{#if hasRecords && page.earlierRecordsPruned && page.nextBefore === undefined && !loading && failure === undefined}<footer class={css.retentionEnd}><div class={css.retentionLine}><span>{t('delivery.pruned')}</span><Tooltip label={t('delivery.retention')} side="top" portal>{#snippet children(attach, events)}<button type="button" class={css.retentionInfo} aria-label={t('delivery.retention')} aria-expanded={retentionOpen} aria-controls={retentionId} use:attach {...events({ onclick: () => { retentionOpen = !retentionOpen; } })}><IconInfoOutlineRegular size={14} /></button>{/snippet}</Tooltip></div>{#if retentionOpen}<div id={retentionId} class={css.retentionRule}><p>{t('delivery.retentionBounds', { days: page.retention.days, records: page.retention.records })}</p><p>{t('delivery.retentionExplanation')}</p></div>{/if}</footer>{/if}</div>
