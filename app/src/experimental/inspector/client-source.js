// Client-side dependencies of packages/experimental/inspector/src/client/plugin.ts. disposeInspectorResources and
// INSPECTOR_BOOTSTRAP_ROUTE are ported verbatim (shared/dispose.ts, shared/web.ts); the bootstrap parser is
// bootstrap-codec.js; the Client transport (client/bridge/controller.ts → transport.ts, inspection/realm.ts) and the
// query service (shared/service.ts) are the original modules ported under ./src (same paths as the original
// package), reusing the copies already carried under app/src/client-modules and app/src/ported.

export { parseInspectorClientBootstrap } from './bootstrap-codec.js';
export { startInspectorClient } from './src/client/bridge/controller.js';
export { createInspectorService } from './src/shared/service.js';
/** shared/bridge/buffer.ts (carried in client-modules). */
export { maxStatePayloadBytes } from '../../client-modules/packages/experimental/inspector/src/shared/bridge/buffer.js';

/** shared/web.ts: INSPECTOR_BOOTSTRAP_PATH.slice(1). */
export const INSPECTOR_BOOTSTRAP_ROUTE = 'api/experimental-inspector/bootstrap';

/** shared/dispose.ts: release registrations in reverse order, then close the source even after failures. */
export async function disposeInspectorResources(disposers, close, message) {
  const failures = [];
  for (const dispose of [...disposers].reverse().concat(close)) {
    try { await dispose(); } catch (error) { failures.push(error); }
  }
  if (failures.length > 0) throw new AggregateError(failures, message);
}
