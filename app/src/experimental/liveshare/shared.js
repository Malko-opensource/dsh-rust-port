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

let nextId = 0;
/** A page-unique control id, standing in for React's useId in this package's state factories. */
export function controlId() {
  nextId += 1;
  return `l${nextId}`;
}
