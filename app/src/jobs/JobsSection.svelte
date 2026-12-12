<!-- Port of JobsSection (packages/client/ui-jobs/src/client/JobsSection.tsx @ 841f76d): the Session panel section for
     the Session's background jobs. Mounting it keeps the roster stream open; it renders nothing until the Session can
     see a job, so the panel hides the section with its title. Live rows come first; settled rows fold under a count
     that expands and clears client-side. Each group shows five rows and then a fold control, once that holds back two
     rows or more; the choice is kept per Session in the registration's store. Expanding an observable row starts its
     observation stream, and collapsing it, folding it out of the list, or unmounting stops it. A running row carries a
     two-press stop button when the reader may kill jobs. -->
<script>
  import { untrack } from 'svelte';
  import FactoryOutlet from '../FactoryOutlet.svelte';
  import HoverCardGroup from '../primitives/HoverCardGroup.svelte';
  import { IconChevronDownOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { FOLD_LIMIT, KILL_ARM_MS, KILL_FAILED_MS, NO_JOBS, isLive, isObservable, ordered } from './jobs.js';
  import JobItem from './JobItem.svelte';
  import css from '../ported/packages/client/ui-jobs/src/client/JobsSection.module.css';
  let { sessionId, useJobs, watchRows, observe, killJob, useStore, actions, renderFactorySlot, t, useAccess } = $props();
  const mayKill = $derived(useAccess('job/kill'));
  const jobs = $derived(useJobs(state => state.rows[sessionId]) ?? NO_JOBS);
  const observedViews = $derived(useJobs(state => state.observed));
  let expandedKey = $state(undefined);
  let now = $state(Date.now());
  const settledOpen = $derived(useStore(state => state.settledOpen));
  const cleared = $derived(useStore(state => state.cleared));
  const unfolded = $derived(useStore(state => state.unfolded));
  let killPhase = $state.raw(undefined);

  const rows = $derived(ordered(jobs));
  const liveRows = $derived(rows.filter(isLive));
  const settledRows = $derived(rows.filter(job => !isLive(job) && cleared[String(job.id)] !== true));
  const settledExpanded = $derived(settledOpen ?? liveRows.length === 0);
  const liveFoldable = $derived(liveRows.length > FOLD_LIMIT + 1);
  const shownLive = $derived(liveFoldable && !unfolded.live ? liveRows.slice(0, FOLD_LIMIT) : liveRows);
  const settledFoldable = $derived(settledRows.length > FOLD_LIMIT + 1);
  const openSettled = $derived(settledExpanded ? settledRows : NO_JOBS);
  const shownSettled = $derived(settledFoldable && !unfolded.settled ? openSettled.slice(0, FOLD_LIMIT) : openSettled);

  // The roster follows the mounted section: one stream while it lives, released with it.
  $effect(() => watchRows(sessionId));

  // The clock only runs while the list shows something that moves.
  const liveCount = $derived(liveRows.length);
  $effect(() => {
    if (liveCount === 0) return;
    now = Date.now();
    const timer = setInterval(() => { now = Date.now(); }, 1_000);
    return () => { clearInterval(timer); };
  });

  // Observation follows visibility.
  const expandedRow = $derived(expandedKey === undefined ? undefined : [...shownLive, ...shownSettled].find(job => String(job.id) === expandedKey));
  const activeJob = $derived(expandedRow !== undefined && isObservable(expandedRow) ? expandedRow.id : undefined);
  $effect(() => {
    if (activeJob === undefined) return;
    return observe(sessionId, activeJob);
  });

  // An armed kill disarms on a timer, and a failed one clears its hint; the pending phase waits for the request or the
  // row's own status flip.
  $effect(() => {
    const phase = killPhase;
    if (phase === undefined || phase.state === 'pending') return;
    const timer = setTimeout(() => { killPhase = undefined; }, phase.state === 'armed' ? KILL_ARM_MS : KILL_FAILED_MS);
    return () => { clearTimeout(timer); };
  });

  // A phase whose row stopped being killable has no button to describe any more. React resets it during its render.
  const killable = $derived(killPhase !== undefined && rows.some(job => String(job.id) === killPhase.key && job.status === 'running'));
  $effect.pre(() => {
    if (killPhase !== undefined && !killable) killPhase = undefined;
  });

  const pressKill = (job) => {
    const key = String(job.id);
    if (killPhase?.key !== key || killPhase.state !== 'armed') {
      killPhase = { key, state: 'armed' };
      return;
    }
    killPhase = { key, state: 'pending' };
    const session = sessionId;
    void killJob(session, key).then((ok) => {
      // An admitted kill stays pending until the jobs frame flips the row to `stopping`.
      const current = untrack(() => killPhase);
      killPhase = current?.key === key && !ok ? { key, state: 'failed' } : current;
    });
  };

  const clearSettled = () => {
    actions.cleared(settledRows.map(job => String(job.id)));
    if (expandedKey !== undefined && settledRows.some(job => String(job.id) === expandedKey)) expandedKey = undefined;
  };
  const toggle = (job) => {
    const key = String(job.id);
    expandedKey = expandedKey === key ? undefined : key;
  };
  const killOf = job => job.status === 'running' && mayKill
    ? { state: killPhase?.key === String(job.id) ? killPhase.state : 'idle', onPress: () => { pressKill(job); } }
    : undefined;
  const foldRequest = (group, hidden) => {
    const label = unfolded[group] ? t('fold.less') : t(`${group}.more`, { count: hidden });
    return renderFactorySlot('conversation.session.panel.fold', {
      expanded: unfolded[group],
      label,
      name: t(`${group}.foldName`, { label }),
      onToggle: () => { actions.unfoldedSet(group, !unfolded[group]); },
    });
  };
</script>
{#snippet item(job)}<JobItem {job} view={isObservable(job) ? observedViews[String(job.id)] : undefined} expanded={expandedKey === String(job.id)} {now}
  onToggle={() => { toggle(job); }} {renderFactorySlot} kill={killOf(job)} {t} />{/snippet}
{#snippet fold(group, hidden)}<li class={css.item}><FactoryOutlet request={foldRequest(group, hidden)} /></li>{/snippet}
{#if liveRows.length + settledRows.length !== 0}<!-- Moving between rows swaps their hover cards without another dwell. --><HoverCardGroup><ul class={css.list}
  data-jobs-section="">{#each shownLive as job (String(job.id))}{@render item(job)}{/each}{#if liveFoldable}{@render fold('live', liveRows.length - FOLD_LIMIT)}{/if}{#if settledRows.length > 0}<li
  class={css.sectionHeader}><button type="button" class={css.sectionToggle} aria-expanded={settledExpanded} onclick={() => { actions.settledOpened(!settledExpanded); }}>{t('section.settledCount',
  { count: settledRows.length })}<IconChevronDownOutlineRegular size={14} className={settledExpanded ? `${css.sectionChevron} ${css.sectionChevronOpen}` : css.sectionChevron} /></button><button
  type="button" class={css.sectionClear} onclick={clearSettled}>{t('section.clear')}</button></li>{/if}{#each shownSettled as job (String(job.id))}{@render item(job)}{/each}{#if settledExpanded && settledFoldable}{@render fold('settled', settledRows.length - FOLD_LIMIT)}{/if}</ul></HoverCardGroup>{/if}
