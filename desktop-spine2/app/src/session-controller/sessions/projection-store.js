/**
 * Generic per-session projection value store (push model; see the
 * session-projection subsystem page, docs/subsystems/session-projection.md):
 * the host is the only computation site; the client holds finished whole
 * values per key in one of two row kinds. A `sequenced` row
 * (`{ value, seq }`) comes from the connected Host — a follow opening
 * baseline, a Session Controller `projection` frame, a list block the Host
 * computed for an attached Session — and merges under **higher seq wins**
 * against other sequenced rows. A `cached` row (`{ value }`) comes from
 * a Host view of the persisted checkpoint, carries no comparable
 * seq, and yields to every sequenced write. No client-side domain folding
 * exists: a domain ships projection support with zero client code. Per-key
 * bare observable faces feed `useProjection` (ui-renderer binds them).
 */
// packages/api/session-controller/src/client/sessions/projection-store.ts (841f76d). The complete module is already
// carried at app/src/session-projection-store.js (adapter-map coverage "full", built on ../../session-notifier.js, the
// same Notifier sessions/notifier.js exports); this path re-exports that single copy. The original's remaining
// exports (SessionProjectionMap, UseProjection, ProjectionsBaseline) are types only.

/**
 * One session's projection values: sequenced writes compare seqs among themselves (higher seq wins), cached writes
 * only fill keys no sequenced row holds, and a baseline discards every cached row before it seeds.
 */
export { ProjectionValueStore } from '../../session-projection-store.js'
