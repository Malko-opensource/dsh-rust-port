// packages/api/session-controller/src/client/sessions/notifier.ts (841f76d). The complete module is already carried
// at app/src/session-notifier.js (adapter-map coverage "full"); this path re-exports that single copy.

/**
 * Batches structural updates in microtasks and stream updates by animation
 * frame. Reads may rebuild a dirty snapshot without consuming the pending
 * subscriber notification.
 */
export { Notifier } from '../../session-notifier.js'
