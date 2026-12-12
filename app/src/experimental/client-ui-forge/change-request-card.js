// Non-component parts of client-ui-forge/src/client/ChangeRequestCard.tsx and openOnLabel of forge-copy.ts.
import { ciSummary, flagOf } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
import { formatAgo } from './format.js';

export const REVIEW = {
  'approved': 'change.review.approved',
  'changes-requested': 'change.review.changesRequested',
  'review-required': 'change.review.required',
  'none': 'change.review.none',
};
export const FAILURE = {
  'not-found': 'change.failure.notFound',
  'unauthenticated': 'change.failure.unauthenticated',
  'rate-limited': 'change.failure.rateLimited',
  'too-large': 'change.failure.unavailable',
  'stale': 'change.failure.unavailable',
  'unsupported': 'change.failure.unavailable',
  'unavailable': 'change.failure.unavailable',
};
export const ROLLUP = { none: 'neutral', pending: 'pending', success: 'success', failure: 'failure' };

/** Name the action that opens a change request on its code host (forge-copy.ts). */
export function openOnLabel(translate, forge) {
  return forge === null ? translate('change.view') : translate('change.viewOn', { forge });
}
/** The unresolved thread count, with `+` when the provider counted only some threads. */
export function threadCount(snapshot, locale) {
  const count = snapshot.unresolvedThreads.toLocaleString(locale);
  return snapshot.threadsTruncated ? `${count}+` : count;
}
export function failureOf(entry) {
  return entry.update !== null && 'failure' in entry.update ? entry.update.failure : undefined;
}
/** The merged or closed fact with its time. */
export function finished(snapshot, now, t) {
  const state = snapshot.state === 'merged' ? t('change.mergedTo', { base: snapshot.baseBranch }) : t('change.state.closed');
  const ago = snapshot.closedAt === null ? undefined : formatAgo(snapshot.closedAt, now, t);
  return ago === undefined ? state : t('time.finished', { state, time: ago });
}
/** The status in words: the checks and the most urgent flag of an open change request, or the merge or close time. */
export function statusText(snapshot, now, t) {
  if (snapshot.state !== 'open') return finished(snapshot, now, t);
  const ci = ciSummary(snapshot);
  const checks = ci.kind === 'failed'
    ? ci.count > 0 ? t('change.ci.failed', { count: ci.count }) : t('change.ci.failedUnlisted')
    : ci.kind === 'cancelled' ? t('change.ci.cancelled', { count: ci.count }) : t(`change.ci.${ci.kind}`);
  const flag = flagOf(snapshot);
  return flag === undefined ? checks : `${checks} · ${t(`change.flag.${flag}`)}`;
}
/** The state dot of the hover card. */
export function dotOf(tone, snapshot) {
  if (tone === 'blocked') return 'error';
  if (snapshot.state !== 'open') return snapshot.state === 'merged' ? 'done' : 'idle';
  return snapshot.checksRollup === 'pending' ? 'ongoing' : snapshot.checksRollup === 'success' ? 'done' : 'idle';
}
/** The hover card's line under the title. */
export function identity(number, snapshot, t) {
  const parts = [
    ...number === null ? [] : [t('change.number', { number })],
    ...snapshot?.state === 'open' && snapshot.draft ? [t('change.state.draft')] : [],
    ...snapshot === null ? [] : [`${snapshot.headBranch} → ${snapshot.baseBranch}`],
  ];
  return parts.length === 0 ? [] : [parts.join(' · ')];
}
/** The aggregate review outcome of an open change request in words, with its tone. */
export function reviewOutcome(snapshot, t) {
  return {
    value: t(REVIEW[snapshot.reviewDecision]),
    tone: snapshot.reviewDecision === 'changes-requested' ? 'error' : snapshot.reviewDecision === 'approved' ? 'success' : undefined,
  };
}
