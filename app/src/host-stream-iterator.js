import {remoteFailure} from './remote-failure.js';

const plain = value => {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  const proto = Object.getPrototypeOf(value);
  return proto === null || proto === Object.prototype;
};

// Only result inspection admits a request body. All other packaged stream
// descriptors preserve argument names without invoking their unused values.
function encodeArguments(endpoint, payload) {
  if (!plain(payload) || Reflect.ownKeys(payload).length !== 1 || !Object.hasOwn(payload, 'args')) return 'null';
  const args = payload.args;
  if (!plain(args)) return 'null';
  const keys = Reflect.ownKeys(args);
  if (endpoint === 'toolResults/watch' && keys.length === 1 && keys[0] === 'request') {
    const request = Object.getOwnPropertyDescriptor(args, 'request')?.value;
    const fields = plain(request) ? Reflect.ownKeys(request) : [];
    if (fields.length === 2 && fields.includes('sessionId') && fields.includes('seq')) {
      const sessionId = Object.getOwnPropertyDescriptor(request, 'sessionId')?.value;
      const seq = Object.getOwnPropertyDescriptor(request, 'seq')?.value;
      if (typeof sessionId === 'string' && typeof seq === 'number' && Number.isFinite(seq)) {
        return JSON.stringify({args:{request:{sessionId, seq}}});
      }
    }
  }
  if (endpoint === 'session/follow' && keys.length === 1 && keys[0] === 'request') {
    // The Host validates the follow request against its strict schema.
    const request = Object.getOwnPropertyDescriptor(args, 'request')?.value;
    if (plain(request)) return JSON.stringify({args:{request}});
  }
  return '{"args":{' + keys.map(key => JSON.stringify(String(key)) + ':null').join(',') + '}}';
}

function tagged(message, marker, cause) {
  return Object.assign(new Error(message, {cause}), {dshRemoteStreamFailure:marker});
}

export function openPackaged(callNative, endpoint, payload, signal, uplink) {
  const stop = new AbortController();
  const lifetime = signal === undefined ? stop.signal : AbortSignal.any([signal, stop.signal]);
  let id, closing, returned = false, releasedUplink = false;
  function releaseUplink() {
    if (releasedUplink || uplink === undefined) return;
    releasedUplink = true;
    void Promise.resolve().then(() => uplink[Symbol.asyncIterator]().return?.()).catch(() => {});
  }
  async function command(name, input) {
    try { return await callNative(name, input); }
    catch (reason) {
      const remote = remoteFailure(reason);
      if (remote) throw tagged(remote.message, {kind:'remote', code:remote.code, details:remote.details}, reason);
      throw tagged(reason instanceof Error ? reason.message : String(reason), {kind:'carrier'}, reason);
    }
  }
  function close() {
    if (id !== undefined) closing ??= command('host_stream_close', {streamId:id});
    return closing;
  }
  function cancelled() {
    releaseUplink();
    void close()?.catch(() => {});
  }
  async function* read() {
    let failed = false;
    try {
      if (endpoint === '$events') releaseUplink();
      lifetime.throwIfAborted();
      lifetime.addEventListener('abort', cancelled, {once:true});
      id = await command('host_stream_open', {endpoint, payload:encodeArguments(endpoint, payload)});
      while (true) {
        lifetime.throwIfAborted();
        const frame = await command('host_stream_next', {streamId:id});
        lifetime.throwIfAborted();
        if (frame === null) return;
        yield JSON.parse(frame);
      }
    } catch (reason) {
      failed = true;
      if (returned) return;
      lifetime.throwIfAborted();
      throw reason;
    } finally {
      lifetime.removeEventListener('abort', cancelled);
      releaseUplink();
      try { await close(); }
      catch (reason) { if (!failed && !lifetime.aborted) throw reason; }
    }
  }
  const iterator = read();
  return {
    [Symbol.asyncIterator]() { return this; },
    next() { return iterator.next(); },
    return(value) {
      returned = true;
      stop.abort();
      releaseUplink();
      return iterator.return(value);
    },
  };
}

