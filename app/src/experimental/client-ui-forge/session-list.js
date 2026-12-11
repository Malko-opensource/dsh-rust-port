// Port of client-ui-forge/src/client/session-list.ts: the forge facts a Session row shows. The React hook
// `useSessionForgeFacts` becomes `sessionFacts`, read inside a `$derived` of the row components.
import { toneOf } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';

const URGENCY = { blocked: 0, open: 1, draft: 2, unknown: 3, merged: 4, closed: 5 };
const NO_FACTS = { worktree: null, changeRequests: [] };

/** Derive a Session's facts from its listed projection values and the change request states by URL. */
export function sessionForgeFacts(values, states) {
  const worktree = values?.forgeWorktree ?? null;
  const changeRequests = (values?.forgeChangeRequests ?? [])
    .filter(binding => !binding.dismissed)
    .map(binding => {
      const state = states.get(binding.url);
      return { url: binding.url, state, tone: toneOf(state ?? null) };
    })
    .sort((left, right) => URGENCY[left.tone] - URGENCY[right.tone]);
  return worktree === null && changeRequests.length === 0 ? NO_FACTS : { worktree, changeRequests };
}

/** Read one Session's facts through the selector hooks; call inside `$derived`. */
export function sessionFacts(useSessions, useStates, sessionId) {
  const values = useSessions(state => state.byId[sessionId]?.projectionValues);
  const states = useStates(snapshot => snapshot.state);
  return sessionForgeFacts(values, states);
}

/** Copy of each checks outcome a row and its hover card name. */
export const CHECKS_LABEL = { pending: 'change.ci.running', success: 'change.ci.passed', failure: 'change.ci.failedUnlisted' };

/** The checks outcome a row shows for a change request. */
export function rowChecks(entry) {
  if (entry.state === undefined || entry.tone === 'merged' || entry.tone === 'closed') return 'none';
  return entry.state.checksRollup;
}

/** Name a change request's state and checks, as one line. */
export function stateLine(entry, t, toneLabel) {
  const state = t(toneLabel[entry.tone]);
  const checks = rowChecks(entry);
  return checks === 'none' ? state : t('list.stateChecks', { state, checks: t(CHECKS_LABEL[checks]) });
}
