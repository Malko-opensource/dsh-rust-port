import {invoke} from '@tauri-apps/api/core';
import {createWebConnectionRpc} from './connection/rpc.js';
import {resolveConnectionConfig} from './connection/recovery.js';
import {leaseForSession} from './desktop.js';
import {remoteFailure} from './remote-failure.js';
import {nativeDocumentStreams} from './native-document-stream.js';

const files = new Set(['workspaceFiles/list', 'workspaceFiles/search', 'workspaceFiles/read', 'workspaceFiles/readBytes', 'workspaceFiles/stat', 'officeKit/render']);
const binary = new Set(['workspaceFiles/readBytes', 'officeKit/render']);

function serviceFailure(endpoint, code, message, field) {
  return {ok:false, error:{code, message:'typert gateway: ' + endpoint + ': ' + message,
    details:{endpoint, ...(field === undefined ? {} : {field})}}};
}

function missingScope(endpoint) {
  return serviceFailure(endpoint, 'gateway/lookup-not-found',
    'lookup provider "workspaceFileScope" did not resolve the requested identity', 'workspaceFileScopeId');
}

export function unpackDocument(endpoint, packet) {
  const bytes = packet instanceof Uint8Array ? packet : new Uint8Array(packet);
  if (bytes.length < 4) throw Error('Incomplete document response');
  const length = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint32(0, true);
  if (length > bytes.length - 4) throw Error('Invalid document metadata length');
  const meta = JSON.parse(new TextDecoder('utf-8', {fatal:true}).decode(bytes.subarray(4, 4 + length)));
  if (binary.has(endpoint)) return {...meta, data:bytes.subarray(4 + length)};
  if (bytes.length !== 4 + length) throw Error('Unexpected document response payload');
  return meta;
}

export function desktopDocumentRpc(callNative = invoke, lookup = leaseForSession, other = createWebConnectionRpc()) {
  const rpc = {
    async call(channel, endpoint, payload, signal) {
      if (channel !== '/api' || (!files.has(endpoint) && endpoint !== 'officeKit/generation')) {
        return other.call(channel, endpoint, payload, signal);
      }
      signal?.throwIfAborted();
      const args = payload?.args ?? {};
      const lease = files.has(endpoint) ? lookup(args.workspaceFileScopeId) : undefined;
      if (files.has(endpoint) && lease === undefined) return missingScope(endpoint);
      let requestId, release;
      const finish = () => {
        if (requestId !== undefined) release ??= callNative('native_document_end', {requestId});
        return release;
      };
      const abort = () => { void finish()?.catch(() => {}); };
      try {
        requestId = await callNative('native_document_begin', {endpoint, lease:lease ?? null});
        signal?.addEventListener('abort', abort, {once:true});
        signal?.throwIfAborted();
        const packet = await callNative('native_document_call', {requestId, args:JSON.stringify(args)});
        signal?.throwIfAborted();
        return {ok:true, value:unpackDocument(endpoint, packet)};
      } catch (error) {
        signal?.throwIfAborted();
        const failure = remoteFailure(error);
        if (failure) return {ok:false, error:failure};
        throw error;
      } finally {
        signal?.removeEventListener('abort', abort);
        await finish();
      }
    },
    ...(other.open === undefined ? {} : {open: (...args) => other.open(...args)}),
  };
  nativeDocumentStreams.set(rpc, (channel, endpoint, payload, signal, _uplink, generation) => {
    if (channel === '/api' && endpoint === 'workspaceFiles/changes')
      return watchDocument(callNative, lookup, endpoint, payload.args, signal, generation);
  });
  return rpc;
}

// The Gateway restores typed remote failures and retries transport failures.
function streamError(message, marker, cause) {
  return Object.assign(new Error(message, {cause}), {dshRemoteStreamFailure:marker});
}

function watchDocument(callNative, lookup, endpoint, args, signal, generation) {
  const stop = new AbortController();
  const lifetime = AbortSignal.any([signal, stop.signal]);
  let requestId, closing, unsubscribe, returned = false;

  const invokeStream = async (command, input) => {
    try { return await callNative(command, input); }
    catch (error) {
      const remote = remoteFailure(error);
      if (remote) throw streamError(remote.message, {kind:'remote', code:remote.code, details:remote.details}, error);
      throw streamError(error instanceof Error ? error.message : String(error), {kind:'carrier'}, error);
    }
  };
  const release = () => {
    if (requestId !== undefined) closing ??= invokeStream('native_document_end', {requestId});
    return closing;
  };
  const cancel = () => {
    unsubscribe?.();
    unsubscribe = undefined;
    void release()?.catch(() => {});
  };

  async function* read() {
    let failed = false;
    try {
      lifetime.throwIfAborted();
      const lease = lookup(args.workspaceFileScopeId);
      if (lease === undefined) {
        const error = missingScope(endpoint).error;
        throw streamError(error.message, {kind:'remote', code:error.code, details:error.details});
      }
      // A lost generation ends the matching watch. The source ChangeFeed
      // restats its target on the replacement generation's ready frame.
      let observed = generation.getSnapshot()?.id;
      unsubscribe = generation.subscribe(() => {
        const current = generation.getSnapshot()?.id;
        if (observed !== undefined && current !== observed)
          stop.abort(streamError('Document watch connection replaced', {kind:'carrier'}));
        observed = current;
      });
      lifetime.addEventListener('abort', cancel, {once:true});
      const encoded = JSON.stringify(args);
      requestId = await invokeStream('native_document_begin', {endpoint, lease});
      for (;;) {
        lifetime.throwIfAborted();
        const frame = await invokeStream('native_document_watch_next', {requestId, args:encoded});
        lifetime.throwIfAborted();
        yield JSON.parse(frame);
      }
    } catch (error) {
      failed = true;
      if (returned) return;
      lifetime.throwIfAborted();
      throw error;
    } finally {
      unsubscribe?.();
      lifetime.removeEventListener('abort', cancel);
      try { await release(); }
      catch (error) { if (!failed && !lifetime.aborted) throw error; }
    }
  }

  const iterator = read();
  return {
    [Symbol.asyncIterator]() { return this; },
    next() { return iterator.next(); },
    return(value) {
      returned = true;
      // A bare async generator would queue return() behind an outstanding
      // pull. Closing its Host request wakes that pull before joining it.
      stop.abort();
      return iterator.return(value);
    },
  };
}

// Selected only by the packaged desktop bootstrap. A supplied connection transport
// owns its original peer identity, even when its server happens to use loopback.
export function nativeDocumentConnection(plugin) {
  return {
    inject:plugin.inject,
    apply(ctx, config) {
      plugin.installConnection(ctx, {
        location:globalThis.location,
        recovery:resolveConnectionConfig(config.recovery.get()),
        transport:{ownsHost:true, rpc:desktopDocumentRpc()},
      });
    },
  };
}
