// Port of client-ui-office-frame-forwarding/src/client/connection.ts: ordered Office operations over the
// `officePreview` Remote namespace and the documents' shared views. Types are described in the original.
import { remoteErrorOf } from '../../gateway/protocol/index.js';
import { FrameForwardingOfficeSession, OfficeFrameTimeoutError } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/frame-forwarding.js';

function geometry(info) {
  if (typeof info?.width !== 'number' || typeof info.height !== 'number' || typeof info.rectangles !== 'string'
    || !Array.isArray(info.parts)) throw new Error('Invalid Office geometry.');
  return info;
}

/** A rendering stop on the Desktop side, which reconnecting addresses instead of restarting the engine. */
export class OfficeChannelError extends Error {
  /**
   * @param {'paused' | 'unavailable'} state - `paused` when the user can reconnect, `unavailable` when no reconnect helps until Desktop restarts.
   * @param {string} message - What stopped rendering.
   */
  constructor(state, message) {
    super(message);
    this.state = state;
    this.name = 'OfficeChannelError';
  }
}

function errorMessage(error) {
  return error instanceof Error ? error.message : String(error);
}

function channelError(result) {
  return result.outcome === 'limited'
    ? new OfficeChannelError('paused', 'Office rendering channel was lost again; automatic reconnection is paused.')
    : new OfficeChannelError('unavailable', result.reason);
}

/** Fixed safety cap on retained pending exchanges; not a deployment tuning setting. */
const MAX_PENDING_REQUESTS = 128;

/** A connection survives tab unmounts; the Host retains documents across renderer failure. */
export class OfficeConnection {
  #leases = new Map();
  #native = new Map();
  #recovering = new Map();
  #operationTimeouts = new Map();
  #failure = undefined;
  #pending = 0;
  #views = new Set();
  #disposed = false;
  #frames;
  #remote;
  #lease;
  /** Unsolicited document-event listeners. */
  listeners = new Set();

  /**
   * @param frames - Renderer-side frame forwarding.
   * @param remote - Generated `officePreview` Remote namespace.
   * @param lease - Open a reconnecting lease for one document: `(documentId, disconnected) => stream`.
   */
  constructor(frames, remote, lease) {
    this.#frames = frames;
    this.#remote = remote;
    this.#lease = lease;
  }

  /** Keep a view's final release callable until it settles, including after the view unmounts.
   * @returns Shared cleanup for the tab, the view and the plugin, or undefined if the plugin is unloading.
   */
  ownView(release) {
    if (this.#disposed) return undefined;
    let closing;
    const close = () => closing ??= release().finally(() => { this.#views.delete(close); });
    this.#views.add(close);
    return close;
  }

  /** Stop admitting views and wait for every document release, including those already in progress. */
  async dispose() {
    this.#disposed = true;
    const results = await Promise.allSettled([...this.#views].map((close) => close()));
    const errors = [];
    for (const result of results) if (result.status === 'rejected') errors.push(result.reason);
    if (errors.length) throw new AggregateError(errors, 'Office document cleanup failed.');
  }

  /** Deliver one engine event to every mounted view. */
  dispatch(event) {
    for (const listener of this.listeners) {
      try {
        listener(event);
      } catch (error) {
        console.error(error);
      }
    }
  }

  /**
   * Fail every open document so its view switches to the format fallback. Afterward every operation except `release`
   * rejects with `error`, including replies that arrive later. Repeated calls have no effect.
   */
  failAll(error) {
    if (this.#failure !== undefined) return;
    this.#failure = error;
    for (const documentId of new Set([...this.#operationTimeouts.keys(), ...this.#native.keys()]))
      this.dispatch({ documentId, event: { kind: 'failure', error: error.message } });
  }

  #throwIfFailed() {
    if (this.#failure !== undefined) throw this.#failure;
  }

  /** Open a document and attach its channel before returning it to the view. */
  async open(fields, progress) {
    this.#throwIfFailed();
    const { sessionId, address, owner, revision, path } = fields;
    const opened = await this.#bounded(async (signal) => {
      for await (const item of this.#remote.open(sessionId, { address, owner, revision, path }, signal)) {
        if (item.kind === 'opened') return item.document;
        try { progress?.(item.stage); } catch (error) { console.error(error); }
      }
      throw new Error('Office open ended without a document.');
    }, undefined);
    this.#operationTimeouts.set(opened.documentId, opened.rendering.operationTimeoutMs);
    try {
      this.#throwIfFailed();
      geometry(opened.info);
      await this.#bounded(() => this.#retain(opened.documentId), opened.rendering.operationTimeoutMs);
      await this.#attachReply(opened);
      this.#throwIfFailed();
      return opened;
    } catch (error) { await this.#releaseFailedOpen(opened.documentId); throw error; }
  }

  async #retain(documentId) {
    const previous = this.#leases.get(documentId);
    const carrier = { disconnected: false };
    const stream = this.#lease(documentId, () => {
      carrier.disconnected = true;
      this.dispatch({ documentId, event: { kind: 'lease', connected: false } });
    });
    this.#leases.set(documentId, stream);
    await previous?.dispose();
    const ready = Promise.withResolvers();
    void (async () => {
      try {
        for await (const frame of stream) {
          frame.accept();
          ready.resolve();
          if (carrier.disconnected) {
            carrier.disconnected = false;
            this.dispatch({ documentId, event: { kind: 'lease', connected: true } });
          }
          if (frame.value.presentation !== undefined) this.dispatch({ documentId, event: frame.value.presentation });
        }
      } catch (error) {
        ready.reject(error);
        if (this.#leases.get(documentId) === stream) {
          const event = remoteErrorOf(error)?.code === 'office/document-expired'
            ? { kind: 'expired' } : { kind: 'failure', error: errorMessage(error) };
          this.dispatch({ documentId, event });
        }
      }
    })();
    return ready.promise;
  }

  /** Bind typed operations to a document, resolving its id when queued work is admitted.
   * @param identify - Current document id.
   * @param schedule - Input ordering for the caller.
   * @param update - Receives geometry changes after attachment.
   */
  document(identify, schedule = (work) => work(), update) {
    const run = (call) => schedule(async () => {
      const id = identify(), recovery = this.#recovering.get(id);
      if (recovery !== undefined) await recovery.catch(() => {}); // Channel listeners receive the recovery outcome.
      this.#throwIfFailed();
      const result = unwrap(await this.#bounded(() => call(id), this.#operationTimeouts.get(id)));
      this.#throwIfFailed();
      if ('documentId' in result) await this.#attachReply(result);
      this.#throwIfFailed();
      return result;
    });
    const updated = (reply) => {
      const info = geometry(reply.info);
      update?.(info);
      return { ...reply, info };
    };
    const remote = this.#remote;
    return {
      info: () => run((id) => remote.info(id)).then((reply) => reply.info === undefined ? reply : updated(reply)),
      part: (part) => run((id) => remote.part(id, part)).then(updated),
      viewport: (value) => run((id) => remote.viewport(id, value)),
      values: (query) => run((id) => remote.values(id, query)),
      pagePreview: (value) => run((id) => remote.pagePreview(id, value)),
      presentation: (control) => run((id) => remote.presentation(id, control)),
      playback: (session, control, signal) => {
        const id = identify();
        return schedule(() => this.#onSession(id, session, () => remote.presentation(id, control), signal));
      },
      input: (value) => run((id) => remote.input(id, value)),
      command: (value) => run((id) => remote.command(id, value)),
      selection: (mime) => run((id) => remote.selection(id, mime)),
    };
  }

  /** Release a Host document even if its connection failed, then retire its local frame receiver.
   * @param state - `'open'` or `'expired'`: an expired Host identity only has renderer resources left to close.
   */
  async release(documentId, state = 'open') {
    const stream = this.#leases.get(documentId);
    this.#leases.delete(documentId);
    await stream?.dispose();
    const recovery = this.#recovering.get(documentId);
    if (recovery !== undefined) await recovery.catch(() => {});
    const session = this.#native.get(documentId);
    try {
      if (state === 'open') unwrap(await this.#bounded(() => this.#remote.release(documentId), this.#operationTimeouts.get(documentId)));
    } finally {
      this.#operationTimeouts.delete(documentId);
      this.#native.delete(documentId);
      await session?.close();
    }
  }

  async #releaseFailedOpen(documentId) {
    try { await this.release(documentId); } catch (error) { console.warn('Office failed open cleanup failed.', error); }
  }

  /** Send a whole-window paint and wait only for its Host acknowledgement.
   * @returns Host status, or undefined when channel replacement cancels this queued paint; the successor mount repaints.
   */
  async requestFrame(documentId, value, generation) {
    const session = this.#native.get(documentId);
    if (session === undefined) throw new Error('Office shared rendering is unavailable.');
    return this.#onSession(documentId, session, () => this.#remote.paint(documentId, { ...value, frame: { generation } }));
  }

  async #onSession(documentId, session, send, signal) {
    const recovery = this.#recovering.get(documentId);
    if (recovery !== undefined) await recovery.catch(() => {});
    // Viewport versions and slideshow streams belong to the mount and channel that issued them.
    if (this.#native.get(documentId) !== session || signal?.aborted) return undefined;
    this.#throwIfFailed();
    const result = unwrap(await this.#bounded(send, this.#operationTimeouts.get(documentId)));
    this.#throwIfFailed();
    return result;
  }

  /** The channel owner for a mounted document, or undefined before attachment and after release. */
  frameForwardingSession(documentId) {
    return this.#native.get(documentId);
  }

  /** Classify a mount version race without reporting an engine failure. */
  engineViewportStale(error) {
    const remote = remoteErrorOf(error);
    return remote?.code === 'office/frame-retry' && remote.details.reason === 'stale';
  }

  /** Classify a rendering failure by the recovery a view offers: 'recovering', 'paused' or 'fallback'. */
  renderStop(error) {
    if (error instanceof OfficeChannelError) return error.state === 'paused' ? 'paused' : 'fallback';
    // A mount, canvas, or video failure is terminal for the browser backend; reconnecting the channel cannot repair it.
    return this.#frames.discardReason(error) === 'lost' ? 'recovering' : 'fallback';
  }

  /** Whether a window paint failed only because its frame came late (frame deadline or the engine's surface wait). */
  frameWaitExpired(error) {
    const remote = remoteErrorOf(error);
    return error instanceof OfficeFrameTimeoutError || (remote?.code === 'office/frame-retry' && remote.details.reason === 'credit-timeout');
  }

  /**
   * Ask the Host to connect a document to a new frame-forwarding channel and draw through it. One recovery runs per
   * document at a time; other requests of the document wait for it. Mounted views follow it through `channel` events.
   * @param trigger - `automatic` after the channel was lost, limited by the Host; `user` when the user asked.
   */
  recover(documentId, trigger) {
    const pending = this.#recovering.get(documentId);
    if (pending !== undefined) return pending;
    if (this.#failure !== undefined) return Promise.reject(this.#failure);
    const recovery = (async () => {
      const result = unwrap(await this.#bounded(() => this.#remote.reconnect(documentId, trigger),
        this.#operationTimeouts.get(documentId)));
      this.#throwIfFailed();
      if (result.outcome === 'reconnected') await this.#attachReply(result.status);
      return result;
    })().finally(() => { this.#recovering.delete(documentId); });
    this.#recovering.set(documentId, recovery);
    this.#dispatchChannel(documentId, 'recovering');
    void recovery.then((result) => {
      if (result.outcome === 'reconnected') this.#dispatchChannel(documentId, 'reconnected');
      else {
        const { state, message } = channelError(result);
        this.#dispatchChannel(documentId, state, message);
      }
    }, (error) => { this.#dispatchChannel(documentId, 'paused', errorMessage(error)); });
    return recovery;
  }

  #dispatchChannel(documentId, state, message) {
    this.dispatch({ documentId, event: { kind: 'channel', state, ...message === undefined ? {} : { message } } });
  }

  async #attachReply(reply) {
    if (typeof reply.documentId === 'string' && reply.nativeView !== undefined) {
      const documentId = reply.documentId;
      const descriptor = reply.nativeView;
      const old = this.#native.get(documentId);
      if (old?.rx.rx !== descriptor.rx) {
        const rx = this.#frames.connect(descriptor.rx);
        const session = new FrameForwardingOfficeSession(rx, descriptor.frameTimeoutMs);
        this.#native.set(documentId, session);
        // A lost channel is replaced even when no request is waiting for a frame; a failed channel fails its document
        // even while no view mounts it, for example in a hidden tab.
        void rx.closed.then((cause) => {
          if (this.#native.get(documentId) !== session) return;
          if (cause === 'lost')
            void this.recover(documentId, 'automatic').catch(() => { /* recover reported it to mounted views */ });
          else if (cause === 'failed') this.dispatch({ documentId, event: { kind: 'failure', error: 'Office frame channel failed.' } });
        });
        try { await old?.close(); } catch (error) { console.warn('Office retired view cleanup failed.', error); }
      }
    }
  }

  /** Cap retained exchanges; the Host owns open deadlines before a document supplies its operation budget. */
  async #bounded(exchange, timeoutMs) {
    if (this.#pending >= MAX_PENDING_REQUESTS) throw new Error('Office input is busy.');
    this.#pending++;
    const lifetime = new AbortController();
    const expired = timeoutMs === undefined ? undefined : new Promise((_resolve, reject) => {
      const timer = setTimeout(() => {
        reject(new Error('Office operation timed out.'));
        lifetime.abort();
      }, timeoutMs);
      lifetime.signal.addEventListener('abort', () => { clearTimeout(timer); }, { once: true });
    });
    try {
      const request = exchange(lifetime.signal);
      return await (expired === undefined ? request : Promise.race([request, expired]));
    } finally {
      lifetime.abort();
      this.#pending--;
    }
  }
}

function unwrap(result) {
  if (!result.ok) throw result.error;
  return result.value;
}
