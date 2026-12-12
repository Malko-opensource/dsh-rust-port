// Non-component parts of client-ui-forge/src/client/ChangeRequestOverview.tsx: check grouping, summaries, and the
// busy and complete-checks state (useBusy, useCompleteChecks) as rune factories.
import { untrack } from 'svelte';
import { checkCounts, checkDuration } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
import { formatDuration } from './format.js';

/** Milliseconds between the last keystroke of a reviewer search and the listing it reads. */
export const SEARCH_DELAY_MS = 150;
/** Avatars the review row shows before it counts the rest. */
export const AVATARS = 3;

const ATTENTION = ['failed', 'running', 'cancelled'];
const QUIET = ['passed', 'other'];
const GROUP_LABEL = {
  failed: 'checks.group.failed',
  running: 'checks.group.running',
  cancelled: 'checks.group.cancelled',
  passed: 'checks.group.passed',
  other: 'checks.group.other',
};

function groupOf(check) {
  switch (check.state) {
    case 'failure': return 'failed';
    case 'pending': return 'running';
    case 'success': return 'passed';
    case 'cancelled': return 'cancelled';
    case 'neutral':
    case 'skipped': return 'other';
  }
}

/** Group checks by outcome, leaving out empty groups. */
export function checkGroups(checks, kind) {
  return (kind === 'attention' ? ATTENTION : QUIET)
    .map(group => ({ group, label: GROUP_LABEL[group], checks: checks.filter(check => groupOf(check) === group) }))
    .filter(entry => entry.checks.length > 0);
}

/** How long a check took, or that it is queued or running. */
export function checkTime(check, t) {
  if (check.state === 'pending') return t(check.startedAt === null ? 'change.check.queued' : 'change.check.running');
  const elapsed = checkDuration(check);
  return elapsed === undefined ? '' : formatDuration(elapsed, t);
}

/** The checks outcome in a few words: what needs attention, else that all passed. */
export function checksValue(snapshot, t) {
  if (snapshot.checksTruncated) return t('change.checks.truncated', { count: snapshot.checks.length });
  const counts = checkCounts(snapshot.checks);
  const parts = [
    ...counts.failed > 0 ? [t('change.checks.failed', { count: counts.failed })] : [],
    ...counts.running > 0 ? [t('change.checks.running', { count: counts.running })] : [],
    ...counts.cancelled > 0 ? [t('change.checks.cancelled', { count: counts.cancelled })] : [],
  ];
  return parts.length > 0 ? parts.join(' · ') : t('checks.allPassed', { count: counts.passed + counts.other });
}

function rerunnable(checks) {
  const running = new Set(checks.flatMap(check => check.state === 'pending' && check.rerun !== null ? [check.rerun] : []));
  return checks.some(check => check.state === 'failure' && check.rerun !== null && !running.has(check.rerun));
}

/** The rerun of failed checks, when the change request is open, the signed-in user may rerun, and a rerun can start. */
export function rerunOf(displayed, rerunChecks) {
  return displayed.state === 'open' && displayed.canRerunChecks && rerunnable(displayed.checks) ? rerunChecks : undefined;
}

/** The reviewers a review can be asked of again: people who reviewed and are not asked now. */
export function reviewersToAskAgain(reviewers) {
  return reviewers.filter(reviewer => reviewer.kind !== 'bot' && !reviewer.requested && reviewer.verdict !== null);
}

/** The issue's label: `#n` within the change request's repository, else `owner/name#n`. */
export function issueLabel(issue, snapshot) {
  const { owner, name } = snapshot.ref.repository;
  const same = issue.repository.owner.toLowerCase() === owner.toLowerCase()
    && issue.repository.name.toLowerCase() === name.toLowerCase();
  return same ? `#${issue.number}` : `${issue.repository.owner}/${issue.repository.name}#${issue.number}`;
}

/** One action at a time per control (useBusy). Call during component initialization. */
export function createBusy() {
  let busy = $state(false);
  return {
    get busy() { return busy; },
    run(action) {
      busy = true;
      void action().finally(() => { busy = false; });
    },
  };
}

/**
 * Complete a check list the poll read only in part (useCompleteChecks): while `active()`, read the complete list of
 * the snapshot's head, and stop when it ends or the head moves. Call during component initialization.
 */
export function createCompleteChecks(snapshot, active, readChecks) {
  let read = $state.raw({ kind: 'idle' });
  let attempt = $state(0);
  // The read is keyed on scalar fields, as the original's dependency list is: a poll that replaces the snapshot with the
  // same URL, head and truncation leaves a running or finished read alone.
  const keyUrl = $derived(snapshot().url);
  const keyHead = $derived(snapshot().headSha);
  const keyTruncated = $derived(snapshot().checksTruncated);
  $effect(() => {
    const url = keyUrl, headSha = keyHead, checksTruncated = keyTruncated;
    const on = active(), reader = readChecks();
    void attempt;
    return untrack(() => {
      if (!on || !checksTruncated || reader === undefined) { read = { kind: 'idle' }; return; }
      const controller = new AbortController();
      read = { kind: 'loading' };
      void (async () => {
        try {
          const result = await reader(url, headSha, controller.signal);
          if (!controller.signal.aborted) read = { kind: 'ready', snapshot: result };
        } catch (error) {
          if (!controller.signal.aborted) read = { kind: 'failed', message: error instanceof Error ? error.message : String(error) };
        }
      })();
      return () => { controller.abort(); };
    });
  });
  return {
    get displayed() { const current = snapshot(); return read.kind === 'ready' && read.snapshot.headSha === current.headSha ? read.snapshot : current; },
    get read() { return read; },
    retry() { attempt += 1; },
  };
}
