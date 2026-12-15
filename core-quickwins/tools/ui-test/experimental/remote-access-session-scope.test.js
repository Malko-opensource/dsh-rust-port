// The product remote-access Client (app/src/remote-access/) under the product Session scope (app/src/session-scope/):
// the remote-access entry applies over a fake Host `remote` (a hand-driven `remoteAccess/follow` stream), session-scope
// applies over the Session controller bench, and the Session access Hooks (`useSessionAccess`, the scope's
// `useAccess`) and `uiSession.whenAccess` follow the real `remoteAccess` service rather than a stub.
import { Context } from '../../../app/src/ported/vendor/cordis/src/index.js';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as remoteAccessPlugin from '../../../app/src/remote-access/index.js';
import { REMOTE_ACCESS_SNAPSHOT_KEY } from '../../../app/src/remote-access/snapshot.js';
import * as sessionScopePlugin from '../../../app/src/session-scope/index.js';
import { createSessionsBench, roots, sessionId } from './session-bench.js';

/** One controllable generation of `remoteAccess/follow`, standing in for the Gateway-owned carrier. */
class FakeAccessStream {
  frames = [];
  wake;
  done = false;
  failure;
  constructor(options) { this.options = options; }
  push(frame) { this.frames.push(frame); this.wake?.(); }
  fail(error) { this.failure = error; this.wake?.(); }
  restart() {}
  async dispose() { this.done = true; this.wake?.(); }
  async *[Symbol.asyncIterator]() {
    while (!this.done) {
      if (this.failure !== undefined) throw this.failure;
      const frame = this.frames.shift();
      if (frame !== undefined) {
        yield { generation: 1, value: frame, accept: () => {} };
        continue;
      }
      await new Promise((resolve) => { this.wake = resolve; });
    }
  }
}

const S1 = sessionId('s1');
const S2 = sessionId('s2');
const GRANTED = {
  type: 'baseline',
  owner: false,
  grants: [
    { resource: { kind: 'global' }, actions: ['session/list'] },
    { resource: { kind: 'session', id: S1 }, actions: ['session/fork', 'session/prompt'] },
  ],
};

async function mount(initial) {
  const ctx = new Context();
  const bench = createSessionsBench(ctx);
  let stream;
  const follow = vi.fn();
  const unmount = vi.fn(async () => {});
  const remote = {
    $mount: vi.fn(async () => unmount),
    $stream: (options) => { stream = new FakeAccessStream(options); return stream; },
    remoteAccess: { follow },
  };
  const contributions = [];
  const slots = {
    provideRoot: vi.fn((contribution) => { contributions.push(contribution); return () => {}; }),
    installScope: vi.fn(),
    bindStoreScope: vi.fn(),
  };
  ctx.provide('remote', remote);
  ctx.provide('slots', slots);
  ctx.provide('sessions', bench.sessions);
  if (initial === undefined) Reflect.deleteProperty(globalThis, REMOTE_ACCESS_SNAPSHOT_KEY);
  else Reflect.set(globalThis, REMOTE_ACCESS_SNAPSHOT_KEY, JSON.parse(JSON.stringify(initial)));
  let disposeAccess;
  const access = ctx.plugin({
    inject: remoteAccessPlugin.inject,
    apply: async (pluginCtx) => { disposeAccess = await remoteAccessPlugin.apply(pluginCtx); },
  });
  await access.await();
  // The generated namespace arrives after the mount, as `$mount` provides it.
  ctx.provide('remote.remoteAccess', remote.remoteAccess);
  await vi.waitFor(() => { expect(stream).toBeDefined(); });
  const scope = ctx.plugin(sessionScopePlugin);
  await scope.await();
  expect(ctx.get('uiSession')).toBeDefined();
  const accessRoot = contributions.find(root => root.keyedHooks?.remoteAccess !== undefined);
  const sessionRoot = contributions.find(root => root.keyedHooks?.sessionAccess !== undefined);
  return {
    ctx, bench, remote, slots, follow, unmount,
    stream: () => stream,
    useRemoteAccess: action => accessRoot.keyedHooks.remoteAccess(action),
    useSessionAccess: (id, action) => sessionRoot.keyedHooks.sessionAccess(id, action),
    dispose: async () => { await disposeAccess?.(); },
  };
}

afterEach(async () => {
  Reflect.deleteProperty(globalThis, REMOTE_ACCESS_SNAPSHOT_KEY);
  await Promise.all(roots.splice(0).map(ctx => ctx.fiber.dispose()));
  vi.restoreAllMocks();
});

describe('remote-access under session-scope', () => {
  it('mounts the generated remoteAccess contribution and starts closed without an injected baseline', async () => {
    const env = await mount();
    expect(env.remote.$mount).toHaveBeenCalledOnce();
    expect(env.remote.$mount.mock.calls[0][0].package).toBe('@deepseek-ai/dsh-api-remote-access');
    expect(Object.keys(env.remote.$mount.mock.calls[0][0].methods)).toEqual(['remoteAccess/follow']);
    expect(env.useSessionAccess(S1, 'session/fork').getSnapshot()).toBe(false);
    expect(env.useRemoteAccess('session/list').getSnapshot()).toBe(false);
    // Only the stream factory reaches the namespace.
    expect(env.follow).not.toHaveBeenCalled();
    env.stream().options.open(new AbortController().signal);
    expect(env.follow).toHaveBeenCalledOnce();
    env.stream().push(GRANTED);
    await vi.waitFor(() => { expect(env.useSessionAccess(S1, 'session/fork').getSnapshot()).toBe(true); });
    expect(env.useRemoteAccess('session/list').getSnapshot()).toBe(true);
    await env.dispose();
    expect(env.unmount).toHaveBeenCalledOnce();
  });

  it('answers useSessionAccess and the scope useAccess from the remoteAccess service sources', async () => {
    const env = await mount(GRANTED);
    const { ctx, bench } = env;
    // `useSessionAccess(sessionId, action)` is the service's identity-stable Session resource source.
    const rootFork = env.useSessionAccess(S1, 'session/fork');
    expect(rootFork).toBe(ctx.remoteAccess.source('session', S1, 'session/fork'));
    expect(env.useSessionAccess(S1)).toBeUndefined();
    expect(rootFork.getSnapshot()).toBe(true);
    expect(env.useSessionAccess(S1, 'session/list').getSnapshot()).toBe(false);
    expect(env.useSessionAccess(S2, 'session/fork').getSnapshot()).toBe(false);
    // The Session scope's `useAccess(action)` reads the bound Session's answer from the same source.
    const first = bench.reference(bench.binding(S1));
    const second = bench.reference(bench.binding(S2));
    const scoped = ctx.uiSession.bindingSource(first).getSnapshot();
    expect(scoped.keyedHooks.access('session/fork')).toBe(rootFork);
    const otherScoped = ctx.uiSession.bindingSource(second).getSnapshot();
    expect(otherScoped.keyedHooks.access('session/fork')).toBe(ctx.remoteAccess.source('session', S2, 'session/fork'));
    expect(otherScoped.keyedHooks.access('session/fork').getSnapshot()).toBe(false);
    // Each stream generation opens with its baseline; increments follow it.
    env.stream().push(GRANTED);
    // Frames move both Hooks: a grant for s2, then removal of s1.
    const changed = vi.fn();
    rootFork.subscribe(changed);
    env.stream().push({ type: 'upsert', grant: { resource: { kind: 'session', id: S2 }, actions: ['session/fork'] } });
    await vi.waitFor(() => { expect(otherScoped.keyedHooks.access('session/fork').getSnapshot()).toBe(true); });
    env.stream().push({ type: 'remove', resource: { kind: 'session', id: S1 } });
    await vi.waitFor(() => { expect(scoped.keyedHooks.access('session/fork').getSnapshot()).toBe(false); });
    expect(changed).toHaveBeenCalled();
    // A terminal failure turns a non-owner's answers false.
    vi.spyOn(ctx.logger, 'error').mockImplementation(() => undefined);
    env.stream().fail(new Error('carrier closed for good'));
    await vi.waitFor(() => { expect(otherScoped.keyedHooks.access('session/fork').getSnapshot()).toBe(false); });
    await env.dispose();
  });

  it('keeps owner answers true from the injected owner baseline, even after the stream fails', async () => {
    const env = await mount({ type: 'baseline', owner: true });
    const report = vi.spyOn(env.ctx.logger, 'error').mockImplementation(() => undefined);
    expect(env.useSessionAccess(S1, 'session/fork').getSnapshot()).toBe(true);
    const failure = new Error('typert gateway: remoteAccess/follow: no active Remote method exports this endpoint');
    env.stream().fail(failure);
    await vi.waitFor(() => { expect(report).toHaveBeenCalledOnce(); });
    expect(report).toHaveBeenCalledWith('access snapshot stream failed; owner access answers are unaffected', failure);
    expect(env.useSessionAccess(S1, 'session/fork').getSnapshot()).toBe(true);
    const guarded = vi.fn(() => () => {});
    env.ctx.uiSession.whenAccess(S1, 'session/fork', guarded);
    expect(guarded).toHaveBeenCalledOnce();
    await env.dispose();
  });

  it('runs uiSession.whenAccess through whenResourceAccess: installs on grant, disposes on loss, leaves with its caller', async () => {
    const env = await mount();
    const log = [];
    const caller = env.ctx.plugin({
      inject: ['uiSession'],
      apply: (callerCtx) => {
        callerCtx.uiSession.whenAccess(S1, 'session/fork', function* () {
          log.push('install');
          yield () => { log.push('dispose first'); };
          yield () => { log.push('dispose second'); };
        });
      },
    });
    await caller.await();
    expect(log).toEqual([]);
    env.stream().push(GRANTED);
    await vi.waitFor(() => { expect(log).toEqual(['install']); });
    // A grant on another Session or on the global resource leaves s1's answer, and its installation, alone.
    env.stream().push({ type: 'upsert', grant: { resource: { kind: 'session', id: S2 }, actions: ['session/fork'] } });
    env.stream().push({ type: 'remove', resource: { kind: 'session', id: S1 } });
    await vi.waitFor(() => { expect(log).toEqual(['install', 'dispose second', 'dispose first']); });
    env.stream().push({ type: 'upsert', grant: { resource: { kind: 'session', id: S1 }, actions: ['session/fork'] } });
    await vi.waitFor(() => { expect(log).toHaveLength(4); });
    expect(log[3]).toBe('install');
    await caller.dispose();
    expect(log.slice(4)).toEqual(['dispose second', 'dispose first']);
    await env.dispose();
  });
});
