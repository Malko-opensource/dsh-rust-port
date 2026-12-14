// Port of packages/experimental/inspector/src/client/plugin.ts (+ index.ts): Client Cordis plugin that publishes
// browser observations to the Inspector Worker and, once its source is connected, registers the bottom panel
// (page.js). Same plugin name, inject list, effect labels, warnings and replacement/rollback order as the original.
// The bootstrap parser (bootstrap-codec.js), the WebSocket Client transport and the query service (src/**, ported
// from the original package) are wired through client-source.js.
import { publishCordisTree } from '../../client-modules/packages/experimental/inspector/src/client/inspection/cordis.js';
import {
  createInspectorService, disposeInspectorResources, INSPECTOR_BOOTSTRAP_ROUTE, maxStatePayloadBytes,
  parseInspectorClientBootstrap, startInspectorClient,
} from './client-source.js';

/** Cordis plugin name shared with the Host face. */
export const name = 'experimental-inspector';
/** This transport root has no Client service dependencies. */
export const inject = [];

export async function apply(ctx) {
  const session = new InspectorClientSession(ctx);
  ctx.effect(() => () => session.dispose(), 'experimental-inspector: Client lifetime');
  ctx.on('connection/reset', () => {
    void session.refresh().catch((error) => {
      ctx.logger.warn('experimental-inspector: Client connection failed; reconnect or reload the page to retry', error);
    });
  });
  const injected = globalThis.__DSH_INSPECTOR__;
  if (injected !== undefined) await session.connect(parseInspectorClientBootstrap(injected));
  else await session.refresh();
}

class InspectorClientSession {
  lifetime = new AbortController();
  pending = Promise.resolve();
  bootstrap;
  release;
  constructor(ctx) { this.ctx = ctx; }
  refresh() { return this.enqueue(() => this.readBootstrap()); }
  connect(bootstrap) { return this.enqueue(() => this.replace(bootstrap)); }
  async readBootstrap() {
    let response;
    try {
      response = await fetch(INSPECTOR_BOOTSTRAP_ROUTE, { signal: this.lifetime.signal });
    } catch (error) {
      this.connectionFailed(error);
      return;
    }
    if (!response.ok) {
      this.connectionFailed(new Error(`Inspector bootstrap failed: HTTP ${response.status}`));
      return;
    }
    const value = await response.json();
    await this.replace(parseInspectorClientBootstrap(value));
  }
  connectionFailed(error) {
    if (this.lifetime.signal.aborted) return;
    this.ctx.logger.warn('experimental-inspector: Client connection failed; reconnect or reload the page to retry', error);
  }
  enqueue(task) {
    const pending = this.pending.then(() => {
      this.lifetime.signal.throwIfAborted();
      return task();
    });
    this.pending = pending.catch((error) => { void error; /* The caller owns failure reporting. */ });
    return pending;
  }
  async replace(bootstrap) {
    this.lifetime.signal.throwIfAborted();
    if (this.bootstrap?.endpoint === bootstrap.endpoint && this.bootstrap.protocol === bootstrap.protocol) return;
    await this.release?.();
    this.release = undefined;
    this.bootstrap = undefined;
    let source;
    try {
      source = await startInspectorClient(bootstrap);
    } catch (error) {
      this.connectionFailed(error);
      return;
    }
    const disposers = [];
    const dispose = () => disposeInspectorResources(disposers, () => { source.close(); }, 'experimental-inspector: Client disposal failed');
    try {
      this.lifetime.signal.throwIfAborted();
      disposers.push(publishCordisTree(this.ctx, source, {
        maxNodes: bootstrap.maxCordisNodes,
        maxBytes: maxStatePayloadBytes(bootstrap.maxFrameBytes),
      }));
      disposers.push(this.ctx.provide('inspector', createInspectorService(source)));
      const panel = this.ctx.inject(['slots', 'shortcuts', 'locale'], async (ctx) => {
        const { registerInspectorPage } = await import('./page.js');
        registerInspectorPage(ctx, source.sourceId);
      });
      disposers.push(() => panel.dispose());
    } catch (error) {
      try {
        await dispose();
      } catch (cleanupError) {
        this.ctx.logger.error('experimental-inspector: Client initialization rollback failed', cleanupError);
      }
      throw error;
    }
    this.bootstrap = bootstrap;
    this.release = dispose;
  }
  async dispose() {
    this.lifetime.abort();
    await this.pending;
    await this.release?.();
    this.release = undefined;
  }
}
