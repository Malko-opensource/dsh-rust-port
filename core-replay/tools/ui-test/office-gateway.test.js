// @vitest-environment node
import {expect, it, vi} from 'vitest';
import {Context} from '../../app/src/ported/vendor/cordis/src/index.js';
import {ResourceRegistry} from '../../app/src/client-modules/packages/client/resources/src/client/resources.js';
import {installConnection} from '../../app/src/connection/index.js';
import * as registry from '../../app/src/gateway/registry/client/index.js';
import * as gateway from '../../app/src/gateway/client/index.js';
import * as remotes from '../../app/src/gateway/remotes/index.js';
import * as workspaceFiles from '../../app/src/workspace-files/index.js';
import {RemoteError} from '../../app/src/gateway/protocol/index.js';

const windows = it.runIf(process.platform === 'win32');
const remotePath = '/srv/team/report.docx';
const session = 'operator-session';
const metadata = {absolutePath: remotePath, bytes: 4, version: 'file-v1'};
const encoded = (rpcId, result) => Response.json({type: 'server-response', rpcId, result});

function download(rpcId, fields, bytes) {
  const form = new FormData();
  form.set('metadata', JSON.stringify({type: 'server-response', rpcId, result: {ok: true, value: {...fields, data: null}},
    attachments: [{codec: 'bytes', path: ['data'], part: 'attachment-0'}]}));
  form.set('attachment-0', new Blob([Uint8Array.from(bytes)]));
  return new Response(form);
}

async function mountGateway(reply) {
  const requests = [], streams = [];
  const ctx = new Context();
  installConnection(ctx, {interactions: 'answer', transport: {
    async fetch(route, init) {
      const frame = JSON.parse(init.body);
      requests.push({route, frame, signal: init.signal});
      expect(init.method).toBe('POST');
      expect(frame.type).toBe('client-request');
      expect(route).toBe('api/' + frame.method);
      return reply(frame, init.signal);
    },
    async *openStream(endpoint, payload, signal) {
      streams.push({endpoint, payload, signal});
      if (endpoint === '$events') yield {type: 'ready', clientId: 'cid', host: {home: '/srv'}};
      else if (endpoint === 'workspaceFiles/changes') yield {kind: 'ready'};
      else throw Error('Unexpected stream ' + endpoint);
      if (!signal.aborted) await new Promise(resolve => signal.addEventListener('abort', resolve, {once: true}));
    },
  }});
  try {
    await ctx.plugin(registry);
    await ctx.plugin(gateway);
    await ctx.plugin(remotes);
    const resources = new ResourceRegistry(ctx);
    ctx.provide('resources', resources);
    await ctx.plugin(workspaceFiles);
    return {ctx, requests, streams, resources};
  } catch (error) {
    await ctx.fiber.dispose();
    throw error;
  }
}

windows('resolves a remote Office resource through the session watcher and the generated multipart Gateway methods', async () => {
  const {ctx, requests, streams, resources} = await mountGateway(({rpcId, method}) => {
    switch (method) {
      case 'workspaceFiles/stat': return encoded(rpcId, {ok: true, value: metadata});
      case 'workspaceFiles/readBytes': return download(rpcId, {...metadata, offset: 0, eof: false}, [80]);
      case 'officeKit/generation': return encoded(rpcId, {ok: true, value: 'engine-v1'});
      case 'officeKit/render': return download(rpcId, {...metadata, bytes: 4, offset: 0, eof: true,
        generation: 'engine-v1', missingFonts: ['Example Sans']}, [37, 80, 68, 70]);
      default: throw Error('Unexpected method ' + method);
    }
  });
  const source = resources.source('dsh-resource://file/session/' + session + '/report.docx');
  const unsubscribe = source.subscribe(() => {});
  try {
    await vi.waitFor(() => expect(source.getSnapshot()).toMatchObject({status: 'live', value: metadata}));
    expect(streams.find(s => s.endpoint === 'workspaceFiles/changes').payload).toEqual({
      args: {workspaceFileScopeId: session, path: 'report.docx'},
    });
    const signal = new AbortController().signal;
    expect(await ctx.remote.workspaceFiles.readBytes(session, 'report.docx', {range: {offset: 0, length: 1}}, signal))
      .toMatchObject({ok: true, value: {data: Uint8Array.of(80), version: metadata.version}});
    expect(await ctx.remote.officeKit.generation(signal)).toEqual({ok: true, value: 'engine-v1'});
    const converted = await ctx.remote.officeKit.render(session, 'report.docx', 'foreground', signal);
    expect(converted).toMatchObject({ok: true, value: {data: Uint8Array.of(37, 80, 68, 70), missingFonts: ['Example Sans']}});
    expect(requests.map(r => [r.frame.method, r.frame.payload.args])).toEqual([
      ['workspaceFiles/stat', {workspaceFileScopeId: session, path: 'report.docx'}],
      ['workspaceFiles/readBytes', {workspaceFileScopeId: session, path: 'report.docx', options: {range: {offset: 0, length: 1}}}],
      ['officeKit/generation', {}],
      ['officeKit/render', {workspaceFileScopeId: session, path: 'report.docx', priority: 'foreground'}],
    ]);
    expect(new Set(requests.map(r => r.frame.rpcId)).size).toBe(requests.length);
  } finally {
    unsubscribe();
    await ctx.fiber.dispose();
  }
  expect(streams.every(s => s.signal.aborted)).toBe(true);
});

windows('preserves lookup and conversion errors, cancellation, and rejects absolute resource addresses before a Host call', async () => {
  const entered = Promise.withResolvers();
  const code = 'document-render/failed';
  const {ctx, requests, resources} = await mountGateway(({rpcId, method}, signal) => {
    if (method === 'workspaceFiles/readBytes') {
      return encoded(rpcId, {ok: false, error: {code: 'gateway/lookup-not-found', message: 'Missing session', details: {}}});
    }
    if (method === 'officeKit/render') {
      return encoded(rpcId, {ok: false, error: {code, message: 'Source changed', details: {reason: 'source-changed'}}});
    }
    if (method === 'officeKit/generation') {
      entered.resolve(signal);
      return new Promise((_, reject) => signal.addEventListener('abort', () => reject(signal.reason), {once: true}));
    }
    throw Error('Unexpected method ' + method);
  });
  const source = resources.source('dsh-resource://file/absolute/srv/team/report.docx');
  const unsubscribe = source.subscribe(() => {});
  try {
    await vi.waitFor(() => expect(source.getSnapshot()).toMatchObject({status: 'failed', failure: {code: 'workspace-file/unknown-workspace'}}));
    expect(requests).toHaveLength(0);
    const missing = await ctx.remote.workspaceFiles.readBytes('missing', '/srv/team/report.docx', {});
    expect(missing).toMatchObject({ok: false, error: {code: 'gateway/lookup-not-found'}});
    const rendered = await ctx.remote.officeKit.render(session, 'report.docx', 'foreground');
    expect(rendered.error).toBeInstanceOf(RemoteError);
    expect(rendered.error).toMatchObject({code, details: {reason: 'source-changed'}});
    const controller = new AbortController();
    const pending = ctx.remote.officeKit.generation(controller.signal);
    const postedSignal = await entered.promise;
    controller.abort(new Error('Tab closed'));
    expect(postedSignal.aborted).toBe(true);
    expect(await pending).toMatchObject({ok: false, error: {code: 'gateway/cancelled'}});
    expect(requests).toHaveLength(3);
  } finally {
    unsubscribe();
    await ctx.fiber.dispose();
  }
});
