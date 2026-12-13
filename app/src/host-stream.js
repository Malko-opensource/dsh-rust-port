import {invoke} from '@tauri-apps/api/core';
import {createWebConnectionRpc} from './connection/rpc.js';
import {resolveConnectionConfig} from './connection/recovery.js';
import {leaseForSession} from './desktop.js';
import {desktopDocumentRpc} from './native-document-rpc.js';
import {nativeDocumentStreams} from './native-document-stream.js';
import {openPackaged} from './host-stream-iterator.js';
import {remoteFailure} from './remote-failure.js';

const sessionCommands = new Map([
  ['session/fork', 'session_fork'], ['session/prompt', 'session_prompt'],
  ['session/cancel', 'session_cancel'], ['session/updateQueue', 'session_update_queue'],
  ['session/create', 'session_create'], ['session/modelCatalog', 'session_model_catalog'],
  ['session/selectModel', 'session_select_model'],
]);

const sessionHostEndpoints = new Set([
  'session/list', 'session/page', 'session/events', 'session/projections', 'session/rename', 'session/attachment', 'session/search',
]);

// Remote methods only a plugin of the native root serves (plugin_host::gateway).
const pluginRemoteEndpoints = new Set(['agentTeams/setEnabled']);

const scheduleEndpoints = new Set([
  'schedule/catalog', 'schedule/list', 'schedule/view', 'schedule/create', 'schedule/edit', 'schedule/deleteInactive',
  'schedule/run',
]);

export function packagedHostRpc(callNative = invoke, lookup = leaseForSession, unary = createWebConnectionRpc(), generation) {
  const local = createWebConnectionRpc(undefined, (endpoint, payload, signal, uplink) => {
    if (endpoint === 'workspaceFiles/changes') {
      const owner = generation?.();
      if (owner) return nativeDocumentStreams.get(rpc)('/api', endpoint, payload, signal, uplink, owner);
    }
    return openPackaged(callNative, endpoint, payload, signal, uplink);
  });
  const rpc = desktopDocumentRpc(callNative, lookup, {
    async call(channel, endpoint, payload, signal) {
      const args = payload?.args?.request;
      const sessionCommand = sessionCommands.get(endpoint);
      const fileUpload = endpoint === 'fileUploads/upload';
      const sessionHost = sessionHostEndpoints.has(endpoint);
      const pluginRemote = pluginRemoteEndpoints.has(endpoint);
      if (channel !== '/api' || (!sessionCommand && !sessionHost && !pluginRemote && !fileUpload && endpoint !== 'schedule/history' && !scheduleEndpoints.has(endpoint))) {
        return unary.call(channel, endpoint, payload, signal);
      }
      signal?.throwIfAborted();
      try {
        const request = JSON.stringify(args ?? null);
        let packet;
        if (pluginRemote) {
          packet = await callNative('plugin_remote_request', {endpoint, request: JSON.stringify(payload?.args ?? null)});
        } else if (fileUpload) {
          packet = await callNative('session_file_upload', {
            sessionId: JSON.stringify(payload?.args?.agentId ?? null),
            request,
          });
        } else if (sessionHost) {
          // The native read stops at its next check when the caller aborts.
          const requestId = crypto.randomUUID();
          const cancel = () => { callNative('session_host_cancel', {requestId}).catch(() => {}); };
          signal?.addEventListener('abort', cancel, {once: true});
          try {
            packet = await callNative('session_host_request', {endpoint, request, requestId});
          } finally {
            signal?.removeEventListener('abort', cancel);
          }
        } else if (sessionCommand) {
          packet = await callNative(sessionCommand, {request});
        } else if (endpoint === 'schedule/history') {
          packet = await callNative('schedule_delivery_history', {request});
        } else {
          packet = await callNative('schedule_request', {endpoint, request});
        }
        signal?.throwIfAborted();
        return JSON.parse(packet);
      } catch (error) {
        signal?.throwIfAborted();
        const failure = remoteFailure(error);
        if (failure) return {ok:false, error:failure};
        throw error;
      }
    },
    open:local.open,
  });
  return rpc;
}

export function packagedHostConnection(plugin) {
  return {
    inject:plugin.inject,
    apply(ctx, config) {
      return plugin.installConnection(ctx, {
        location:globalThis.location,
        recovery:resolveConnectionConfig(config.recovery.get()),
        transport:{ownsHost:true, rpc:packagedHostRpc(undefined, undefined, undefined, () => ctx.get('connection')?.generation)},
      });
    },
  };
}

