/** Client scope generations route local events independently of Host Agent residency. */
// packages/api/session-controller/src/client/scope.ts (841f76d). The complete runtime (createScope, scopeOf,
// scopeIdentityOf; same cordis Context.filter rule) is already carried at
// app/src/client-modules/packages/api/session-controller/src/client/scope.js. This path re-exports that single copy so
// every importer shares one module-private scope tag symbol. AgentContext and AgentScopeHandle are types only.

/**
 * createScope(ctx, key): mint an Agent scope under `ctx`: a no-op plugin fiber whose context
 * carries the agent tag and the dispatch filter — untagged listeners are
 * admitted globally, tagged listeners only for the same Client generation.
 * Registrations through the returned ctx dispose with the fiber.
 *
 * scopeOf(ctx): read the nearest agent tag inherited by a context (the session id), or undefined for root contexts.
 *
 * scopeIdentityOf(ctx): read the exact generation identity inherited by a Client Context, or undefined for an
 * unscoped Context.
 */
export {
  createScope,
  scopeOf,
  scopeIdentityOf,
} from '../client-modules/packages/api/session-controller/src/client/scope.js'
