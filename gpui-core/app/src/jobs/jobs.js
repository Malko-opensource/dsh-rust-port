// Plain logic of packages/client/ui-jobs/src/client/JobsSection.tsx @ 841f76d: row order, status semantics, durations,
// and the terminal panel's copy.

/** Stable empty list so a session with no jobs keeps one array identity. */
export const NO_JOBS = Object.freeze([]);

/** Rows a group shows before its fold control holds the rest back. */
export const FOLD_LIMIT = 5;

/** How long an armed kill waits for its confirming press before disarming. */
export const KILL_ARM_MS = 3_000;

/** How long a failed kill keeps its hint before the button resets. */
export const KILL_FAILED_MS = 4_000;

export function isLive(job) {
  return job.status === 'running' || job.status === 'stopping';
}

/** Whether the row offers an output panel: every live job and a settled one that left retained output behind. */
export function isObservable(job) {
  return isLive(job) || job.output.total > 0;
}

/** The one-line qualifier beside the status: live progress while running, the terminal reason once settled. */
export function jobDetail(job) {
  return job.progress ?? job.detail;
}

function assertNever(value) {
  throw new Error(`unhandled job status: ${JSON.stringify(value)}`);
}

/**
 * Status marker semantics. `stopping` and `killed` share the attention color, as does a job that finished with a
 * nonzero exit code; `failed` means the job itself broke.
 */
export function dotState(job) {
  switch (job.status) {
    case 'running': return 'ongoing';
    case 'stopping': return 'warning';
    case 'completed': return job.exitCode === undefined || job.exitCode === 0 ? 'done' : 'warning';
    case 'killed': return 'warning';
    case 'failed': return 'error';
    default: return assertNever(job.status);
  }
}

export function statusLabel(status, t) {
  switch (status) {
    case 'running': return t('status.running');
    case 'stopping': return t('status.stopping');
    case 'completed': return t('status.completed');
    case 'killed': return t('status.killed');
    case 'failed': return t('status.failed');
    default: return assertNever(status);
  }
}

/** Elapsed time in at most two adjacent units; hours is the widest unit. */
export function formatDuration(elapsedMs, t) {
  const total = Math.max(0, Math.floor(elapsedMs / 1_000));
  const seconds = total % 60;
  const minutes = Math.floor(total / 60) % 60;
  const hours = Math.floor(total / 3_600);
  if (hours > 0) return t('duration.hours', { hours, minutes });
  if (minutes > 0) return t('duration.minutes', { minutes, seconds });
  return t('duration.seconds', { seconds });
}

/** Localized display copy for the embedded terminal panel. */
export function terminalLabels(t) {
  return {
    commandLine: line => t('terminal.commandLine', { n: line }),
    signal: signal => t('terminal.signal', { signal }),
    exitCode: code => t('terminal.exitCode', { code }),
    noExitCode: t('terminal.noExitCode'),
    running: t('terminal.running'),
    failed: t('terminal.failed'),
    done: t('terminal.done'),
    copy: t('terminal.copy'),
    copied: t('terminal.copied'),
    noOutput: t('terminal.noOutput'),
    collapseAria: t('terminal.collapseAria'),
    collapse: t('terminal.collapse'),
    expandAria: hidden => t('terminal.expandAria', { n: hidden }),
    expand: hidden => t('terminal.expand', { n: hidden }),
  };
}

/**
 * Live rows first, the most recently started first, then settled rows newest-first; two rows that settled in the same
 * millisecond fall back to start order.
 */
export function ordered(jobs) {
  return [...jobs].sort((left, right) => {
    const liveLeft = isLive(left);
    if (liveLeft !== isLive(right)) return liveLeft ? -1 : 1;
    if (liveLeft) return right.startedAt - left.startedAt;
    const finished = (right.finishedAt ?? right.startedAt) - (left.finishedAt ?? left.startedAt);
    return finished !== 0 ? finished : left.startedAt - right.startedAt;
  });
}
