import { Deque } from './ported/packages/util/deque/src/index.ts';
import { Channel, invoke } from '@tauri-apps/api/core';
import { remoteFailure } from './remote-failure.js';
import { command, setSessionPin } from './desktop.js';
import { RemoteError } from './ported/packages/typert/protocol/src/remote-error.js';
import { carrierFailure, cancelledFailure, isRemoteFailure } from './workspace-failure.js';
import { WorkspaceController } from './workspace-controller.js';
import { ClientWorkspaceModel } from './workspace-model.js';
import { acceptIncrement } from './workspace-increments.js';

// Fold native carrier failures before the model reconciles optimistic changes.
function endpoint(method, invokeHost) {
  const name = 'workspace/' + method;
  return async request => {
    try {
      return {ok: true, value: await invokeHost(request)};
    } catch (error) {
      return isRemoteFailure(error) ? {ok: false, error} : carrierFailure(name, error);
    }
  };
}

function unavailable(method) {
  const name = 'workspace/' + method;
  return {ok: false, error: new RemoteError('gateway/method-unavailable',
    'typert gateway: ' + name + ': active Service "workspaceController" has no callable method "' + method + '"',
    {endpoint: name})};
}

async function initializeDefault(signal) {
  const name = 'workspace/initializeDefault';
  if (signal?.aborted) return cancelledFailure(name, signal.reason);
  let lease, closing;
  const close = () => {
    if (lease !== undefined) closing ??= invoke('close_workspace_lookup', {lease})
      .catch(error => console.error('Workspace lookup cleanup failed', error));
    return closing;
  };
  async function request() {
    try {
      lease = await invoke('begin_workspace_lookup');
      if (signal?.aborted) return cancelledFailure(name, signal.reason);
      const raw = await invoke('initialize_default_workspace', {lease});
      if (signal?.aborted) return cancelledFailure(name, signal.reason);
      return {ok:true, value:raw === null ? undefined : JSON.parse(raw)};
    } catch (error) {
      if (signal?.aborted) return cancelledFailure(name, signal.reason);
      const remote = remoteFailure(error);
      return remote ? {ok:false, error:remote} : carrierFailure(name, error);
    } finally {
      await close();
    }
  }
  if (!signal) return request();
  let abort;
  const cancelled = new Promise(resolve => {
    abort = () => { void close(); resolve(cancelledFailure(name, signal.reason)); };
  });
  signal.addEventListener('abort', abort, {once:true});
  try {
    return await Promise.race([request(), cancelled]);
  } finally {
    signal.removeEventListener('abort', abort);
  }
}

export function createWorkspaceList() {
  return new ClientWorkspaceModel({
    create: endpoint('create', request => command('create_workspace', request)),
    rename: endpoint('rename', request => command('rename_workspace', request)),
    delete: endpoint('delete', request => command('delete_workspace', request)),
    insertBefore: endpoint('insertBefore', request => command('order_workspace', request)),
    insertSessionBefore: endpoint('insertSessionBefore', request => command('order_workspace_session', request)),
    unarchiveSession: endpoint('unarchiveSession', request => command('unarchive_workspace_session', request)),
    pinSession: endpoint('pinSession', ({sessionId}) => setSessionPin(sessionId, true)),
    unpinSession: endpoint('unpinSession', ({sessionId}) => setSessionPin(sessionId, false)),
    initializeDefault,
    archiveSession: () => unavailable('archiveSession')
  });
}

export function installDesktopWorkspaces(ctx) {
  const model = createWorkspaceList();
  new WorkspaceController(ctx, model);
}

export function followWorkspaceList(model, failed) {
  model.handleCarrierFailure();
  const subscription = crypto.randomUUID();
  const waiting = new Deque();
  let live = true, registered = false, installed = false;
  function dispose() {
    live = false;
    waiting.clear();
    if (registered) {
      registered = false;
      void invoke('unfollow_workspaces', {subscription}).catch(error => console.error('Workspace stream cleanup failed', error));
    }
  }
  function fail(error) {
    if (!live) return;
    dispose();
    const cause = isRemoteFailure(error) ? error : remoteFailure(error) ?? carrierFailure('workspace/follow', error).error;
    model.handleStreamFailure(cause);
    failed(cause);
  }
  const frames = new Channel(raw => {
    if (!live) return;
    try {
      const frame = JSON.parse(raw);
      if (installed) acceptIncrement(model, frame);
      else waiting.pushBack(frame);
    } catch (error) { fail(error); }
  });
  const ready = invoke('follow_workspaces', {subscription, frames}).then(raw => {
    registered = true;
    if (!live) return dispose();
    const frame = JSON.parse(raw);
    if (frame.type !== 'baseline') throw Error('Workspace stream is missing its opening snapshot');
    model.replaceBaseline(frame.value);
    while (waiting.size) acceptIncrement(model, waiting.popFront());
    installed = true;
  }).catch(fail);
  return {ready, dispose};
}
