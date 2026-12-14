// Port of packages/experimental/liveshare/src/client/owner-display.ts: the owner's display name for surfaces
// that do not receive the owner status as props (the shared-session attribution line). The React hook
// `useOwnerDisplay` becomes the observable `ownerDisplay` ({subscribe, getSnapshot}); Svelte readers use
// `snapshot(ownerDisplay)` from sidebar-snapshot.js inside $derived.
import { readOwnerIdentity } from '../../ported/packages/experimental/liveshare/src/client/owner-identity.ts';

let current = {};
const listeners = new Set();

/** Observable owner display facts ({subjectId?, displayName?}). */
export const ownerDisplay = {
  subscribe(listener) { listeners.add(listener); return () => { listeners.delete(listener); }; },
  getSnapshot: () => current,
};

/** Record the owner identity the host reported. */
export function rememberOwnerDisplay(identity) {
  if (identity.subjectId === current.subjectId && identity.displayName === current.displayName) return;
  current = identity;
  for (const listener of [...listeners]) listener();
}

/** Forget the name when the face unloads or the identity stops being verified. */
export function forgetOwnerDisplay() {
  if (current.subjectId === undefined && current.displayName === undefined) return;
  current = {};
  for (const listener of [...listeners]) listener();
}

/** Read the owner identity the host reports and remember its display name. */
export async function rememberOwnerIdentity(shares) {
  if (typeof shares.identity !== 'function') return;
  try {
    const reported = await shares.identity({});
    if (!reported.ok) { forgetOwnerDisplay(); return; }
    const identity = readOwnerIdentity(reported.value, '');
    if (identity.state === 'verified') rememberOwnerDisplay(identity);
    else forgetOwnerDisplay();
  } catch {
    forgetOwnerDisplay();
  }
}
