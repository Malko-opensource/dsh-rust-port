// @vitest-environment node
import {afterEach, expect, it, vi} from 'vitest';
import {invoke} from '@tauri-apps/api/core';
import {installModuleQueue} from '../../app/src/module-queue.js';
import {packageIds} from '../../app/src/packaged-module-catalog.js';
import {startDesktopModules} from '../../app/src/desktop-modules.js';
import {installDesktopServices} from '../../app/src/desktop-services.js';
import {closeSessionHistory, openSessionHistory} from '../../app/src/desktop.js';
import {desktopDocumentRpc, unpackDocument} from '../../app/src/native-document-rpc.js';
import {packagedHostRpc} from '../../app/src/host-stream.js';
import {nativeDocumentStreams} from '../../app/src/native-document-stream.js';
import {Context} from '../../app/src/ported/vendor/cordis/src/index.js';
import * as connection from '../../app/src/connection/index.js';
import * as registry from '../../app/src/gateway/registry/client/index.js';
import * as gateway from '../../app/src/gateway/client/index.js';
import * as remotes from '../../app/src/gateway/remotes/index.js';
import {ResourceRegistry} from '../../app/src/client-modules/packages/client/resources/src/client/resources.js';
import * as workspaceFiles from '../../app/src/workspace-files/index.js';

vi.mock('@tauri-apps/api/core', async original => ({...await original(), invoke: vi.fn()}));
afterEach(() => {
  vi.mocked(invoke).mockReset();
  vi.unstubAllGlobals();
});

const windows = it.runIf(process.platform === 'win32');
const session = 'session-1', path = '자료/hello.txt';
const lease = 17, requestId = 'request-1';
const stat = {absolutePath: 'C:\\workspace\\자료\\hello.txt', version: 'v1', bytes: 3};
const file = {workspaceFileScopeId: session, path};

windows('routes packaged Schedule history through the owner WebView only', async () => {
  const request = {id:'schedule-1', limit:2, before:'message-2'};
  const fallback = {call:vi.fn(async () => ({ok:true, value:'fallback'}))};
  const native = vi.fn(async () => JSON.stringify({ok:true,value:{id:request.id,records:[]}}));
  const rpc = packagedHostRpc(native, () => undefined, fallback);
  const payload = {args:{request}};
  expect(await rpc.call('/api','schedule/history',payload)).toEqual({ok:true,value:{id:request.id,records:[]}});
  expect(native).toHaveBeenCalledWith('schedule_delivery_history',{request:JSON.stringify(request)});
  const run = {args:{request:{id:request.id}}};
  expect(await rpc.call('/api','schedule/run',run)).toMatchObject({ok:true});
  expect(native).toHaveBeenCalledWith('schedule_request',{endpoint:'schedule/run',request:JSON.stringify(run.args.request)});
  expect(await rpc.call('/other','schedule/run',run)).toEqual({ok:true,value:'fallback'});
  expect(fallback.call).toHaveBeenCalledWith('/other','schedule/run',run,undefined);
  expect(await rpc.call('/api','schedule/list',payload)).toMatchObject({ok:true});
  expect(native).toHaveBeenCalledWith('schedule_request',{endpoint:'schedule/list',request:JSON.stringify(request)});
  expect(await rpc.call('/api','schedule/catalog',{args:{}})).toMatchObject({ok:true});
  expect(native).toHaveBeenCalledWith('schedule_request',{endpoint:'schedule/catalog',request:'null'});
  const deletion = {id:request.id,action:'delete',expectedUpdatedAt:null};
  await rpc.call('/api','schedule/edit',{args:{request:deletion}});
  expect(native).toHaveBeenCalledWith('schedule_request',{endpoint:'schedule/edit',request:JSON.stringify(deletion)});
  await rpc.call('/api','schedule/deleteInactive',{args:{}});
  expect(native).toHaveBeenCalledWith('schedule_request',{endpoint:'schedule/deleteInactive',request:'null'});
  const update = {args:{request:{id:request.id,action:'update',patch:{active:false}}}};
  await rpc.call('/api','schedule/edit',update);
  expect(native).toHaveBeenCalledWith('schedule_request',{endpoint:'schedule/edit',request:JSON.stringify(update.args.request)});
  const resume = {args:{request:{id:request.id,action:'update',patch:{active:true}}}};
  await rpc.call('/api','schedule/edit',resume);
  expect(native).toHaveBeenCalledWith('schedule_request',{endpoint:'schedule/edit',request:JSON.stringify(resume.args.request)});
  const create = {args:{request:{title:'Reminder',prompt:'Run later',timing:{kind:'after',after_seconds:60}}}};
  await rpc.call('/api','schedule/create',create);
  expect(native).toHaveBeenCalledWith('schedule_request',{endpoint:'schedule/create',request:JSON.stringify(create.args.request)});
  const fork = {args:{request:{sessionId:'source-session',atSeq:3,origin:'side'}}};
  await rpc.call('/api','session/fork',fork);
  expect(native).toHaveBeenCalledWith('session_fork',{request:JSON.stringify(fork.args.request)});
  native.mockRejectedValueOnce(JSON.stringify({code:'schedule/input-invalid',message:'invalid limit',details:{code:'invalid_rule'}}));
  expect(await rpc.call('/api','schedule/history',payload)).toMatchObject({
    ok:false,error:{code:'schedule/input-invalid',details:{code:'invalid_rule'}},
  });
});

function packet(metadata, data = []) {
  const json = new TextEncoder().encode(JSON.stringify(metadata));
  const bytes = new Uint8Array(4 + json.length + data.length);
  new DataView(bytes.buffer).setUint32(0, json.length, true);
  bytes.set(json, 4);
  bytes.set(data, 4 + json.length);
  return bytes.buffer;
}

function nativeReply(value, data) {
  return vi.fn(async cmd => {
    if (cmd === 'native_document_begin') return requestId;
    if (cmd === 'native_document_call') return packet(value, data);
    if (cmd === 'native_document_end') return;
    throw Error('Unexpected IPC ' + cmd);
  });
}

function moduleGraph() {
  const ids = [packageIds.moduleSystem, packageIds.connection];
  return {
    rev: 'fixture',
    entries: ids.map(id => ({id, url: 'row/' + id, rev: 'fixture', immediately: id === packageIds.moduleSystem,
      ...(id === packageIds.connection ? {config: {recovery: {backoffBaseMs: 15}}} : {})})),
    batches: ids.map(id => ({phase: id === packageIds.moduleSystem ? 'bootstrap' : 'application',
      url: 'batch/' + id, entries: [id], rev: 'fixture'})),
  };
}

windows.each([
  ['native profile', true, false, 'native'],
  ['native profile with an injected peer', true, true, 'injected'],
  ['external boot with document-relative HTTP', false, false, 'http'],
  ['external boot with an injected peer', false, true, 'injected'],
])('selects the document carrier for %s', async (_, native, injected, expected) => {
  const graph = moduleGraph();
  const readNative = vi.fn(async () => graph);
  const page = native ? {} : {__DSH_BOOT__: graph};
  if (!native) {
    const queue = installModuleQueue(page);
    const modulePlugin = await import('../../app/src/client-modules/packages/client/modules/src/client/index.js');
    queue.load({id:packageIds.moduleSystem, factory:() => modulePlugin});
    queue.load({id:packageIds.connection, factory:() => connection});
  }
  const reply = vi.fn(async (route, init) => {
    const frame = JSON.parse(init.body);
    expect(route).toBe('api/officeKit/generation');
    expect(frame.payload).toEqual({args: {}});
    return Response.json({type: 'server-response', rpcId: frame.rpcId, result: {ok: true, value: 'http'}});
  });
  vi.stubGlobal('fetch', reply);
  const peer = {call: vi.fn(async () => ({ok: true, value: 'injected'}))};
  vi.stubGlobal('__DSH_TRANSPORT__', injected ? {rpc: peer} : undefined);
  vi.mocked(invoke).mockImplementation(nativeReply('native'));

  const loaded = await startDesktopModules(page, readNative);
  let services;
  try {
    expect(loaded.native).toBe(native);
    services = installDesktopServices({}, {}, undefined, loaded);
    await services.ready();
    const result = await services.ctx.connection.rpc.call('/api', 'officeKit/generation', {args: {}});
    expect(result).toEqual({ok: true, value: expected});
    expect(readNative).toHaveBeenCalledTimes(native ? 1 : 0);
    expect(peer.call).toHaveBeenCalledTimes(expected === 'injected' ? 1 : 0);
    expect(reply).toHaveBeenCalledTimes(expected === 'http' ? 1 : 0);
    expect(vi.mocked(invoke).mock.calls).toEqual(expected === 'native' ? [
      ['native_document_begin', {endpoint: 'officeKit/generation', lease: null}],
      ['native_document_call', {requestId, args: '{}'}], ['native_document_end', {requestId}],
    ] : []);
  } finally {
    try { await services?.dispose(); } finally { await loaded.dispose(); }
  }
});

windows('validates the length-prefixed metadata and takes raw bytes only for read and render', () => {
  const window = {offset: 0, eof: true, ...stat};
  const bytes = [0, 0xff, 0x80];
  expect(unpackDocument('officeKit/generation', packet('가-v1'))).toBe('가-v1');
  expect(unpackDocument('workspaceFiles/stat', packet(stat))).toEqual(stat);
  expect(unpackDocument('workspaceFiles/readBytes', packet({...window, bytes: 0}))).toEqual({
    ...window, bytes: 0, data: new Uint8Array(),
  });
  const rendered = {...window, generation: '가-v1', missingFonts: ['ᄀ Sans']};
  // Include unrelated bytes on either side to exercise both the header and data offsets.
  const body = new Uint8Array(packet(rendered, bytes));
  const padded = new Uint8Array(body.length + 7);
  padded.set(body, 3);
  expect(unpackDocument('officeKit/render', padded.subarray(3, 3 + body.length)))
    .toEqual({...rendered, data: Uint8Array.from(bytes)});
  for (let n = 0; n < 4; n++) {
    expect(() => unpackDocument('workspaceFiles/readBytes', new Uint8Array(n))).toThrow(/Incomplete/);
  }
  expect(() => unpackDocument('workspaceFiles/stat', Uint8Array.of(2, 0, 0, 0, 123))).toThrow(/length/);
  expect(() => unpackDocument('officeKit/generation', Uint8Array.of(1, 0, 0, 0, 0xff))).toThrow();
  expect(() => unpackDocument('workspaceFiles/stat', packet(stat, bytes))).toThrow(/Unexpected/);
});

windows('passes the scope slot and byte range exactly, then refuses the closed Session before a Host call', async () => {
  vi.mocked(invoke).mockImplementation(async cmd => {
    if (cmd === 'open_session_history') return lease;
    if (cmd === 'close_session_history') return;
    throw Error('Unexpected IPC ' + cmd);
  });
  const opened = await openSessionHistory('workspace-1', session);
  const bytes = [0x00, 0x80, 0xff];
  const metadata = {...stat, offset: 1, eof: true, bytes: 4};
  const send = nativeReply(metadata, bytes);
  const rpc = desktopDocumentRpc(send);
  const args = {...file, options: {range: {offset: 1, length: 3}}};
  try {
    expect(await rpc.call('/api', 'workspaceFiles/readBytes', {args})).toEqual({
      ok: true, value: {...metadata, data: Uint8Array.from(bytes)},
    });
    expect(send.mock.calls).toEqual([
      ['native_document_begin', {endpoint: 'workspaceFiles/readBytes', lease}],
      ['native_document_call', {requestId, args: JSON.stringify(args)}], ['native_document_end', {requestId}],
    ]);
  } finally {
    await closeSessionHistory(opened);
  }
  send.mockClear();
  expect(await rpc.call('/api', 'workspaceFiles/readBytes', {args})).toMatchObject({ok: false, error: {
    code: 'gateway/lookup-not-found', details: {endpoint: 'workspaceFiles/readBytes', field: 'workspaceFileScopeId'},
  }});
  expect(send).not.toHaveBeenCalled();
});

windows.each(['begin', 'call'])('ends one request when its caller aborts during %s', async phase => {
  const begin = Promise.withResolvers(), entered = Promise.withResolvers(), reply = Promise.withResolvers();
  const controller = new AbortController(), reason = new Error('Tab closed');
  const send = vi.fn(async cmd => {
    if (cmd === 'native_document_begin') return begin.promise;
    if (cmd === 'native_document_call') { entered.resolve(); return reply.promise; }
    if (cmd === 'native_document_end') return;
    throw Error('Unexpected IPC ' + cmd);
  });
  const rpc = desktopDocumentRpc(send, () => lease);
  const args = {...file, priority: 'foreground'};
  const pending = rpc.call('/api', 'officeKit/render', {args}, controller.signal);
  const rejected = expect(pending).rejects.toBe(reason);
  if (phase === 'begin') {
    controller.abort(reason);
    expect(send.mock.calls).toHaveLength(1);
    begin.resolve(requestId);
  } else {
    begin.resolve(requestId);
    await entered.promise;
    controller.abort(reason);
    expect(send.mock.calls.at(-1)).toEqual(['native_document_end', {requestId}]);
    reply.resolve(packet({...stat, offset: 0, eof: true, generation: 'v1', missingFonts: []}, [1]));
  }
  await rejected;
  expect(send.mock.calls).toEqual([
    ['native_document_begin', {endpoint: 'officeKit/render', lease}],
    ...(phase === 'call' ? [['native_document_call', {requestId, args: JSON.stringify(args)}]] : []),
    ['native_document_end', {requestId}],
  ]);
});

windows('forwards other channels and endpoints to the configured carrier with their original receiver and arguments', async () => {
  const frames = [], signal = new AbortController().signal, payload = {args: {id: 5}}, uplink = [];
  const existing = {
    call(...args) { expect(this).toBe(existing); frames.push(args); return Promise.resolve({ok: true, value: 5}); },
    open(...args) { expect(this).toBe(existing); frames.push(args); return uplink; },
  };
  const native = vi.fn(), lookup = vi.fn();
  const rpc = desktopDocumentRpc(native, lookup, existing);
  expect(await rpc.call('/api', 'agent/read', payload, signal)).toEqual({ok: true, value: 5});
  expect(await rpc.call('/other', 'officeKit/render', payload, signal)).toEqual({ok: true, value: 5});
  expect(rpc.open('/api', '$events', payload, signal, uplink)).toBe(uplink);
  expect(frames).toEqual([
    ['/api', 'agent/read', payload, signal], ['/other', 'officeKit/render', payload, signal],
    ['/api', '$events', payload, signal, uplink],
  ]);
  expect(native).not.toHaveBeenCalled();
  expect(lookup).not.toHaveBeenCalled();
});

class PeerSocket extends EventTarget {
  readyState = 0;
  sent = [];
  constructor(url) {
    super();
    this.url = url;
    queueMicrotask(() => {
      if (this.readyState !== 0) return;
      this.readyState = 1;
      this.dispatchEvent(new Event('open'));
    });
  }
  send(text) {
    const frame = JSON.parse(text);
    this.sent.push(frame);
    if (frame.type === 'open' && frame.endpoint === '$events') {
      const data = JSON.stringify({type: 'item', streamId: frame.streamId,
        value: {type: 'ready', clientId: 'fixture', host: {home: 'C:\\workspace'}}});
      this.dispatchEvent(new MessageEvent('message', {data}));
    }
  }
  close() {
    if (this.readyState === 3) return;
    this.readyState = 3;
    this.dispatchEvent(new Event('close'));
  }
}

const changes = 'workspaceFiles/changes';

function watchHandle(send, controller, lookup = () => lease) {
  const rpc = desktopDocumentRpc(send, lookup);
  const generation = {getSnapshot: () => undefined, subscribe: () => () => {}};
  return nativeDocumentStreams.get(rpc)('/api', changes, {args:file}, controller.signal, [], generation);
}

windows.each(['abort', 'return'])('releases a watch allocated after %s during begin without issuing a first pull', async mode => {
  const begin = Promise.withResolvers(), closed = Promise.withResolvers(), closing = Promise.withResolvers();
  const controller = new AbortController(), reason = Error('Tab closed');
  const send = vi.fn(async command => {
    if (command === 'native_document_begin') return begin.promise;
    if (command === 'native_document_end') { closing.resolve(); return closed.promise; }
    throw Error('Unexpected IPC ' + command);
  });
  const iterator = watchHandle(send, controller);
  const first = iterator.next();
  const result = mode === 'return' ? expect(first).resolves.toMatchObject({done:true}) : expect(first).rejects.toBe(reason);
  const finished = mode === 'return' ? iterator.return() : controller.abort(reason);
  expect(send.mock.calls).toEqual([['native_document_begin', {endpoint:changes, lease}]]);
  begin.resolve(requestId);
  await closing.promise;
  closed.resolve();
  await result;
  await finished;
  expect(send.mock.calls).toEqual([
    ['native_document_begin', {endpoint:changes, lease}], ['native_document_end', {requestId}],
  ]);
});

windows.each([
  ['abort', false], ['return', false], ['abort', true], ['return', true],
])('interrupts a blocked pull on %s (after ready = %s) and joins Host cleanup once', async (mode, afterReady) => {
  const waiting = Promise.withResolvers(), pending = Promise.withResolvers(), joined = Promise.withResolvers();
  const controller = new AbortController(), reason = Error('Tab closed');
  let pulls = 0;
  const send = vi.fn(async command => {
    if (command === 'native_document_begin') return requestId;
    if (command === 'native_document_watch_next') {
      if (++pulls === 1 && afterReady) return JSON.stringify({kind:'ready'});
      waiting.resolve();
      return pending.promise;
    }
    if (command === 'native_document_end') {
      pending.reject(JSON.stringify({code:'gateway/cancelled', message:'Watch cancelled', details:{}}));
      return joined.promise;
    }
    throw Error('Unexpected IPC ' + command);
  });
  const iterator = watchHandle(send, controller);
  if (afterReady) expect(await iterator.next()).toEqual({done:false, value:{kind:'ready'}});
  const pull = iterator.next();
  const outcome = mode === 'return' ? expect(pull).resolves.toMatchObject({done:true}) : expect(pull).rejects.toBe(reason);
  await waiting.promise;
  const returned = mode === 'return' ? iterator.return() : controller.abort(reason);
  expect(send.mock.calls.at(-1)).toEqual(['native_document_end', {requestId}]);
  joined.resolve();
  await outcome;
  await returned;
  expect(await iterator.next()).toMatchObject({done:true});
  expect(send.mock.calls.filter(([cmd]) => cmd === 'native_document_end')).toHaveLength(1);
});

windows('keeps watch failures typed and releases a malformed or rejected first pull', async () => {
  const error = {code:'remote-access/denied', message:'Access denied', details:{action:changes, reason:'resource-invalid'}};
  for (const invalidJson of [false, true]) {
    const send = vi.fn(async command => {
      if (command === 'native_document_begin') return requestId;
      if (command === 'native_document_watch_next') {
        if (invalidJson) return '{';
        throw JSON.stringify(error);
      }
      if (command !== 'native_document_end') throw Error('Unexpected IPC ' + command);
    });
    const iterator = watchHandle(send, new AbortController());
    if (invalidJson) await expect(iterator.next()).rejects.toBeInstanceOf(SyntaxError);
    else await expect(iterator.next()).rejects.toMatchObject({message:error.message,
      dshRemoteStreamFailure:{kind:'remote', code:error.code, details:error.details}});
    expect(send.mock.calls).toEqual([
      ['native_document_begin', {endpoint:changes, lease}], ['native_document_watch_next', {requestId, args:JSON.stringify(file)}],
      ['native_document_end', {requestId}],
    ]);
  }
  const send = vi.fn();
  const missing = watchHandle(send, new AbortController(), () => undefined);
  await expect(missing.next()).rejects.toMatchObject({dshRemoteStreamFailure:{
    kind:'remote', code:'gateway/lookup-not-found', details:{endpoint:changes, field:'workspaceFileScopeId'},
  }});
  const unopened = watchHandle(send, new AbortController());
  await unopened.return();
  expect(await unopened.next()).toMatchObject({done:true});
  expect(send).not.toHaveBeenCalled();
});

function fileHost() {
  const entries = new Map(), watches = [], calls = [];
  const state = {stat, missing:false, watchFault:undefined};
  const text = {...stat, offset:2, lines:1, eof:true, text:'한글'};
  const rendered = {...stat, offset:0, eof:true, generation:'engine-v1', missingFonts:['Example Sans']};
  let nextId = 0;
  const send = vi.fn(async (command, input) => {
    if (command === 'native_document_begin') {
      expect(input.lease).toBe(lease);
      const entry = {id:String(++nextId), endpoint:input.endpoint, pulls:0, pending:undefined, ended:false};
      entries.set(entry.id, entry);
      if (entry.endpoint === changes) watches.push(entry);
      return entry.id;
    }
    const entry = entries.get(input.requestId);
    if (!entry || entry.ended) throw Error('Unknown Host request ' + input.requestId);
    if (command === 'native_document_end') {
      entry.ended = true;
      entry.pending?.reject(JSON.stringify({code:'gateway/cancelled', message:'Watch cancelled', details:{}}));
      return;
    }
    const args = JSON.parse(input.args);
    if (command === 'native_document_watch_next') {
      expect(entry.endpoint).toBe(changes);
      expect(args).toEqual(file);
      expect(entry.pending).toBeUndefined();
      entry.pulls++;
      if (state.watchFault) throw JSON.stringify(state.watchFault);
      entry.pending = Promise.withResolvers();
      try { return await entry.pending.promise; } finally { entry.pending = undefined; }
    }
    if (command === 'native_document_call') {
      calls.push([entry.endpoint, args]);
      if (entry.endpoint === 'workspaceFiles/read') return packet(text);
      if (entry.endpoint === 'officeKit/render') return packet(rendered, [0x25, 0x50, 0x44]);
      if (entry.endpoint === 'workspaceFiles/stat') {
        if (state.missing) throw JSON.stringify({code:'workspace-file/not-found', message:'gone', details:{path}});
        return packet(state.stat);
      }
    }
    throw Error('Unexpected IPC ' + command);
  });
  async function deliver(index, frame) {
    await vi.waitFor(() => expect(watches[index]?.pending).toBeDefined());
    watches[index].pending.resolve(JSON.stringify(frame));
  }
  return {state, send, entries, watches, calls, text, rendered, deliver};
}

async function mountFileHost(host) {
  const ctx = new Context(), sockets = [];
  const rpc = desktopDocumentRpc(host.send, id => id === session ? lease : undefined);
  expect(rpc.open).toBeUndefined();
  connection.installConnection(ctx, {interactions:'answer', transport:{
    rpc, streamBaseUrl:'https://desktop.invalid/local/',
    createWebSocket(url) { const socket = new PeerSocket(url); sockets.push(socket); return socket; },
  }});
  try {
    await ctx.plugin(registry);
    await ctx.plugin(gateway);
    await ctx.plugin(remotes);
    const resources = new ResourceRegistry(ctx);
    ctx.provide('resources', resources);
    await ctx.plugin(workspaceFiles);
    await vi.waitFor(() => expect(ctx.connection.generation.getSnapshot()?.id).toBe(1));
    return {ctx, sockets, resource:resources.source('dsh-resource://file/session/' + session + '/' + path)};
  } catch (error) { await ctx.fiber.dispose(); throw error; }
}

windows('waits for watch ready, restats changes and deletion, then refreshes after mux reconnect with a new watch', async () => {
  const host = fileHost();
  const {ctx, sockets, resource} = await mountFileHost(host);
  const unsubscribe = resource.subscribe(() => {}), second = resource.subscribe(() => {});
  try {
    await vi.waitFor(() => expect(host.watches[0]?.pulls).toBe(1));
    expect(host.calls).toEqual([]);
    expect(resource.getSnapshot().status).toBe('loading');
    await host.deliver(0, {kind:'ready'});
    await vi.waitFor(() => expect(resource.getSnapshot()).toEqual({status:'live', value:stat, failure:undefined}));
    expect(host.calls).toEqual([['workspaceFiles/stat', file]]);
    expect(host.watches).toHaveLength(1);

    host.state.stat = {...stat, version:'v2'};
    await host.deliver(0, {kind:'change', change:{absolutePath:stat.absolutePath, version:'v2'}});
    await vi.waitFor(() => expect(resource.getSnapshot().value?.version).toBe('v2'));
    host.state.missing = true;
    await host.deliver(0, {kind:'change', change:{absolutePath:stat.absolutePath, absent:true}});
    await vi.waitFor(() => expect(resource.getSnapshot()).toMatchObject({status:'failed', failure:{code:'workspace-file/not-found'}}));
    second();
    expect(host.watches[0].ended).toBe(false);

    const count = host.calls.length;
    ctx.connection.reconnect();
    await vi.waitFor(() => expect(ctx.connection.generation.getSnapshot()?.id).toBe(2));
    await vi.waitFor(() => expect(host.watches[1]?.pending).toBeDefined());
    expect(host.watches[0].ended).toBe(true);
    expect(host.calls).toHaveLength(count);
    host.state.missing = false;
    host.state.stat = {...stat, version:'v3'};
    await host.deliver(1, {kind:'ready'});
    await vi.waitFor(() => expect(resource.getSnapshot()).toMatchObject({status:'live', value:{version:'v3'}}));
    expect(host.calls.slice(count)).toEqual([['workspaceFiles/stat', file]]);
    expect(sockets.map(socket => socket.sent.filter(f => f.type === 'open').map(f => f.endpoint))).toEqual([['$events'], ['$events']]);
    expect(sockets.map(socket => socket.url)).toEqual(Array(2).fill('wss://desktop.invalid/local/api/remote.mux'));
    expect(sockets[0].readyState).toBe(3);

    const range = {offset:2, limit:1};
    const page = await ctx.remote.workspaceFiles.read(session, path, range);
    expect(page).toEqual({ok:true, value:host.text});
    const pdf = await ctx.remote.officeKit.render(session, path, 'background', new AbortController().signal);
    expect(pdf).toEqual({ok:true, value:{...host.rendered, data:Uint8Array.of(0x25, 0x50, 0x44)}});
    expect(host.calls.slice(-2)).toEqual([['workspaceFiles/read', {...file, range}], ['officeKit/render', {...file, priority:'background'}]]);
  } finally {
    unsubscribe();
    second();
    await ctx.fiber.dispose();
  }
  expect([...host.entries.values()].every(entry => entry.ended && !entry.pending)).toBe(true);
  expect(sockets.every(socket => socket.readyState === 3)).toBe(true);
});

windows('uses the upstream one-stat path when the Host rejects watch setup before ready', async () => {
  const host = fileHost();
  host.state.watchFault = {code:'workspace-file/not-found', message:'Cannot watch target', details:{path}};
  const {ctx, resource} = await mountFileHost(host);
  const unsubscribe = resource.subscribe(() => {});
  try {
    await vi.waitFor(() => expect(resource.getSnapshot()).toMatchObject({status:'live', value:stat}));
    expect(host.calls).toEqual([['workspaceFiles/stat', file]]);
    expect(host.watches.map(watch => [watch.pulls, watch.ended])).toEqual([[1, true]]);
  } finally {
    unsubscribe();
    await ctx.fiber.dispose();
  }
});

windows.each([
  ['workspaceFiles/list', {workspaceFileScopeId:session, path:'.'},
    {path:'', entries:[{name:'자료', type:'directory'}], truncated:false}],
  ['workspaceFiles/search', {workspaceFileScopeId:session, request:{query:'자료', excludedPaths:['tmp'],
    includeHidden:false, respectGitignore:true}}, {matches:[{path:'자료', type:'directory'}], truncated:false, incomplete:false}],
])('delivers %s through the owning history lease', async (endpoint, args, value) => {
  const native = nativeReply(value);
  const other = {call:vi.fn()};
  const rpc = desktopDocumentRpc(native, id => id === session ? lease : undefined, other);
  expect(await rpc.call('/api',endpoint,{args})).toEqual({ok:true,value});
  expect(native.mock.calls).toEqual([
    ['native_document_begin',{endpoint,lease}],
    ['native_document_call',{requestId,args:JSON.stringify(args)}],
    ['native_document_end',{requestId}],
  ]);
  native.mockClear();
  const refused = await rpc.call('/api',endpoint,{args:{...args,workspaceFileScopeId:'elsewhere'}});
  expect(refused.ok).toBe(false);
  expect(native).not.toHaveBeenCalled();
  expect(other.call).not.toHaveBeenCalled();
});
