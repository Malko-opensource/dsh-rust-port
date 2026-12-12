// Values from liveshare's non-client modules that its client files read and that no carried module exports:
// identitySubjectLabel (src/owner-identity.ts), VIEWER_READ_TIMEOUT_MS (src/read-budgets.ts) and
// LIVESHARE_VIEWER_GLOBAL (src/viewer-channel.ts). Same values and behavior as the originals.

/** Window global the Relay's carrier installs on a served viewer page. */
export const LIVESHARE_VIEWER_GLOBAL = '__DSH_LIVESHARE_VIEWER__';

/** Deadline of one viewer-page JSON read. */
export const VIEWER_READ_TIMEOUT_MS = 25_000;

/** Label a verified subject that carries no display name: the subject's trailing part. */
export function identitySubjectLabel(subjectId) {
  const trimmed = subjectId.trim();
  const tail = trimmed.slice(trimmed.lastIndexOf(':') + 1);
  return tail === '' ? trimmed : tail;
}

/**
 * Attachment for the Input primitive's `attach` prop: mirror a controlled value into the `value` attribute
 * (defaultValue), as React does for controlled inputs. Pass `mirrorValue(current)` so the attachment re-runs
 * whenever the value changes.
 */
export const mirrorValue = value => (node) => { node.defaultValue = String(value ?? ''); };
