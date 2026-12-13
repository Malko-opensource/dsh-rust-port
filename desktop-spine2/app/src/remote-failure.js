import { RemoteError } from './ported/packages/typert/protocol/src/remote-error.js';

// Tauri carries the JSON envelope as text to preserve JS string code units.
export function remoteFailure(reason) {
  if (typeof reason !== 'string') return;
  let wire;
  try { wire = JSON.parse(reason); } catch { return; }
  if (wire && typeof wire.code === 'string' && typeof wire.message === 'string' &&
      Object.hasOwn(wire, 'details')) return new RemoteError(wire.code, wire.message, wire.details);
}
