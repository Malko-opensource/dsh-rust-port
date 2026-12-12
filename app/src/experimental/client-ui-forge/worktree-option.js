// Shared copy and helpers of client-ui-forge/src/client/WorktreeToggle.tsx.
import { branchLabel, LOCAL_REF_PREFIX, REMOTE_REF_PREFIX } from '../../client-modules/packages/experimental/client-ui-forge/src/branch-name.js';

/** What the option says about a request's base. */
export function baseTextOf(from, t) {
  return from === null ? t('worktree.baseHead') : t('worktree.base', { branch: branchLabel(from) });
}

/** What the option says about a request that names its branch. */
export function namedTipOf(name, from, t) {
  return from === null ? t('worktree.namedTipHead', { name }) : t('worktree.namedTip', { name, branch: branchLabel(from) });
}

/** The full name of a request's base; earlier panels recorded local branches by their short names. */
export function refOf(from) {
  return from === null || from.startsWith('refs/') ? from : `${LOCAL_REF_PREFIX}${from}`;
}

/** A branch name split into a remote's prefix and the rest; local branches have no prefix. */
export function nameParts(branch, remote) {
  return remote !== undefined && branch.ref.startsWith(REMOTE_REF_PREFIX)
    ? { prefix: `${remote}/`, rest: branch.name.slice(remote.length + 1) }
    : { prefix: '', rest: branch.name };
}

/** What the option shows for a panel state, or undefined while it stays hidden. */
export function optionOf(state) {
  if (state === null || !state.worktree.editable) return undefined;
  const blocker = state.worktree.blocker;
  if (blocker === 'not-git') return undefined;
  const checkout = state.checkout;
  if (checkout.state !== 'ready') return undefined;
  return { blocker, current: checkout.checkout.branch, commit: checkout.checkout.commit };
}

export { LOCAL_REF_PREFIX };
