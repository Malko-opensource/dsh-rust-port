// The non-rendering part of packages/client/ui-workflow-run/src/client/WorkflowRunPanel.tsx @ 841f76d (:28-189):
// status keys, dot states, readable names, counts, the status-driven disclosure state machine and the navigable member
// rule. Types erased; the Svelte components (WorkflowRunPanel.svelte, WorkflowMemberRow.svelte) render with these.

export const STATUS_KEYS = {
  running: 'status.running',
  completed: 'status.completed',
  failed: 'status.failed',
  cancelled: 'status.cancelled',
  interrupted: 'status.interrupted',
};

export function dotState(status) {
  switch (status) {
    case 'running': return 'ongoing';
    case 'completed': return 'done';
    case 'failed': return 'error';
    case 'cancelled':
    case 'interrupted': return 'warning';
    /* v8 ignore next -- WorkflowRunStatus is closed and every variant is handled above. */
    default: return status;
  }
}

export function readablePhase(phase, t) {
  if (phase === null) return t('phase.unassigned');
  return phase === '' ? t('phase.empty') : phase;
}

export function readableMember(label, t) {
  return label === '' ? t('member.empty') : label;
}

function statusCount(status, count, t) {
  return t(`statusCount.${status}`, {count});
}

export function memberCount(count, t) {
  return t(count === 1 ? 'run.members.one' : 'run.members.other', {count});
}

function abnormal(status) {
  return status === 'failed' || status === 'cancelled' || status === 'interrupted';
}

export function phaseDisclosureFacts(phase) {
  const mode = phase.members.some(member => abnormal(member.status))
    ? 'abnormal'
    : phase.members.some(member => member.status === 'running') ? 'running' : 'clean';
  return {mode, activityCount: phase.members.length};
}

export function runDisclosureFacts(status, phases) {
  const mode = abnormal(status) || phases.some(([, facts]) => facts.mode === 'abnormal')
    ? 'abnormal'
    : status === 'running' || phases.some(([, facts]) => facts.mode === 'running')
      ? 'running'
      : 'clean';
  const activityCount = phases.reduce((count, [, facts]) => count + facts.activityCount, 0);
  return {mode, activityCount};
}

export function initialDisclosureState(facts) {
  return {...facts, open: facts.mode !== 'clean', pendingCleanCollapse: false};
}

export function advanceDisclosureState(current, facts, focusWithin) {
  const sameFacts = current.mode === facts.mode && current.activityCount === facts.activityCount;
  if (sameFacts) {
    if (!current.pendingCleanCollapse || focusWithin) return current;
    return {...current, open: false, pendingCleanCollapse: false};
  }
  if (facts.mode === 'clean') {
    const deferCollapse = current.open && focusWithin;
    return {...facts, open: deferCollapse, pendingCleanCollapse: deferCollapse};
  }
  if (current.mode === 'clean' || (facts.mode === 'abnormal' && current.mode !== 'abnormal')) {
    return {...facts, open: true, pendingCleanCollapse: false};
  }
  return {...facts, open: current.open, pendingCleanCollapse: false};
}

export function focusIsWithin(element) {
  if (element === null || element === undefined) return false;
  return element.contains(element.ownerDocument.activeElement);
}

export function collapsePending(state) {
  if (!state.pendingCleanCollapse) return state;
  return {...state, open: false, pendingCleanCollapse: false};
}

export function existingPhaseState(phases, key) {
  const phase = phases.get(key);
  /* v8 ignore next -- mounted phase callbacks are created from this owner map. */
  if (phase === undefined) throw new Error(`Missing disclosure state for phase ${key}`);
  return phase;
}

export function preventPendingHeaderFocus(event) {
  const header = event.currentTarget.querySelector('[data-disclosure-row]');
  /* v8 ignore next -- DisclosureRow always renders its header before the content. */
  if (header === null) throw new Error('Missing disclosure header');
  if (header.contains(event.target)) event.preventDefault();
}

export function phaseStatusSummary(members, t) {
  const counts = new Map();
  for (const member of members) counts.set(member.status, (counts.get(member.status) ?? 0) + 1);
  const count = status => counts.get(status) ?? 0;
  const active = ['running', 'failed', 'cancelled', 'interrupted'].filter(status => count(status) > 0);
  if (active.length === 0) return statusCount('completed', count('completed'), t);
  const visible = active.includes('interrupted') && count('completed') > 0
    ? ['completed', ...active]
    : active;
  return visible.map(status => statusCount(status, count(status), t)).join(' · ');
}

/**
 * Running members whose child Session is listed under this parent with a subagent identity and still running (the
 * observed Session status first, else the list row), mapped to their child mode.
 */
export function navigableMembers(sessions, phases, parentId, statuses) {
  const result = new Map();
  for (const phase of phases) {
    for (const member of phase.members) {
      const child = sessions.byId[member.childId];
      const identity = sessions.projectionsBySession[member.childId]?.values.subagent;
      if (member.status === 'running'
        && child?.parentId === parentId && identity !== undefined && identity !== null
        && (statuses.get(child.id)?.running ?? child.running)) {
        result.set(member.childId, identity.mode);
      }
    }
  }
  return result;
}
