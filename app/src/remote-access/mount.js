// Port of packages/api/remote-access/src/client/mount.ts @ 841f76d (types erased, comments kept).
/**
 * Client access mount: follows the calling Peer's access snapshot, provides
 * the `remoteAccess` Client service, and publishes the global-resource `useRemoteAccess` Hook.
 * The entry module supplies the generated `remoteAccess` contribution, so
 * specs mount a fake one.
 * @module @deepseek-ai/dsh-api-remote-access/src/client/mount
 */

import { Service } from '../ported/vendor/cordis/src/index.js'
import {
  RemoteSnapshotStream,
  RemoteStreamCarrierError,
} from '../gateway/client/index.js'
import { ClientAccessState } from './state.js'
import { whenAllowed } from './when-allowed.js'

/**
 * Every endpoint the Client Remote namespaces declare.
 * @typedef {string} RemoteEndpoint
 */

/**
 * Client access answers over the calling Peer's snapshot; it never issues a request.
 *
 * - `source(kind, id, action)`: Whether the current Peer may call `action` on one resource.
 *   True for the owner; false without a baseline and after a non-owner
 *   stream fails; otherwise whether the resource's grant lists the action.
 *   Only the package that owns a resource kind calls it, to build that kind's
 *   access Hook; other plugins read access through the access Hooks or
 *   `whenAccess`. Returns an identity-stable boolean source for this `(kind, id, action)`.
 * - `whenAccess(action, callback)`: Keep `callback`'s effects installed while the current Peer may call
 *   `action` on the global resource: run it when the answer becomes true,
 *   dispose its effects in reverse order when it becomes false, and run it
 *   again on the next true. The callback runs synchronously when the answer
 *   is already true, as it always is for the owner. Effect forms and fiber
 *   ownership match `ctx.slots.inject`. Returns an idempotent disposer for the
 *   observation and any installed effects.
 * - `whenResourceAccess(kind, id, action, callback)`: {@link whenAccess} for one resource of a declared kind. Only the package
 *   that owns a resource kind calls it, to build that kind's `whenAccess`, as
 *   it builds the kind's access Hook over `source`.
 *
 * Context merge: `ctx.remoteAccess` — Client access answers for the calling Peer.
 * Slot merge: `GlobalStandardProps.useRemoteAccess(action)` — whether the current Peer may call `action` on the global resource.
 * @typedef {object} ClientRemoteAccess
 */

/** The `remoteAccess` Client service over one snapshot owner. */
class ClientRemoteAccessService extends Service {
  /**
   * @param ctx - Client Context the service is provided on.
   * @param state - snapshot owner answering every source.
   */
  constructor(ctx, state) {
    super(ctx, 'remoteAccess')
    this.state = state
  }

  source(kind, id, action) {
    return this.state.resource(kind, id, action)
  }

  // Prototype methods: the Cordis service proxy binds `this.ctx` to the caller's Context.
  whenAccess(action, callback) {
    return whenAllowed(this.ctx, this.state.global(action), callback, `remoteAccess.whenAccess(${JSON.stringify(action)})`)
  }

  whenResourceAccess(kind, id, action, callback) {
    return whenAllowed(this.ctx, this.state.resource(kind, id, action), callback,
      `remoteAccess.whenResourceAccess(${JSON.stringify(kind)}, ${JSON.stringify(id)}, ${JSON.stringify(action)})`)
  }
}

/**
 * Mount the `remoteAccess` namespace, follow the access snapshot, provide the
 * `remoteAccess` Client service, and publish the global-resource `useRemoteAccess` Hook.
 * Answers start from the page's injected baseline, or false without one,
 * and follow the stream's frames from then on.
 * @param ctx - Client root Context injecting `remote` and `slots`.
 * @param contribution - generated `remoteAccess` Remote contribution.
 * @param initial - the page's injected opening baseline, read before the stream connects.
 * @returns disposer that withdraws the namespace after the stream stops.
 */
export async function mountAccess(ctx, contribution, initial) {
  const state = new ClientAccessState(initial)
  new ClientRemoteAccessService(ctx, state)
  ctx.slots.provideRoot({
    keyedHooks: { remoteAccess: action => state.global(action) },
  })
  const unmount = await ctx.remote.$mount(contribution)
  const follow = ctx.inject(['remote.remoteAccess'], (remoteCtx) => {
    const control = createAccessStream(remoteCtx.remote, state, remoteCtx.logger)
    control.start()
    remoteCtx.effect(() => async () => { await control.dispose() }, 'remote-access.client.follow')
  })
  return async () => {
    await follow.dispose()
    await unmount()
  }
}

/**
 * Create the reconnecting access snapshot stream. A carrier loss keeps the
 * last snapshot while the stream reconnects; a terminal failure keeps the
 * owner's answers and turns a non-owner's answers false.
 */
function createAccessStream(remote, state, logger) {
  const stream = remote.$stream({
    name: 'Remote access stream',
    open: signal => remote.remoteAccess.follow(signal),
    ended: accepted => accepted
      ? new RemoteStreamCarrierError('Remote access stream ended without a terminal result')
      : new Error('Remote access stream ended before its opening snapshot'),
  })
  return new RemoteSnapshotStream(stream, {
    name: 'Remote access stream',
    isSnapshot: frame => frame.type === 'baseline',
    replace: (frame) => { state.replace(frame) },
    update: (frame) => { state.update(frame) },
    failed: (error) => {
      // Only a non-owner's answers turn false after a terminal failure, so only its report names the recovery.
      if (state.owner) logger.error('access snapshot stream failed; owner access answers are unaffected', error)
      else logger.error('access snapshot stream failed; reload the page to reconnect', error)
      state.unavailable()
    },
  })
}
