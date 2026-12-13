// Port of packages/experimental/liveshare/src/client/viewer-session-plugin.ts: the viewer-local plugin that reads
// the share the page presents, states the page's condition, opens its one shared Session and keeps every
// composer honest about what this reader may prompt. Same services, effect labels and block reasons.
import { openSharedSession } from '../../client-modules/packages/experimental/liveshare/src/client/viewer-session.js';
import { NS, viewerReasonText } from '../../client-modules/packages/experimental/liveshare/src/client/locales.js';
import { mountViewerStatusBanner } from '../../client-modules/packages/experimental/liveshare/src/client/viewer-status-banner.js';
import { installViewerPluginWarnings, installViewerRpcWarnings } from '../../client-modules/packages/experimental/liveshare/src/client/viewer-plugin-warning.js';
import { PAGE_WIDE_REFUSALS, resetViewerCapabilities, viewerCapabilities }
  from '../../ported/packages/experimental/liveshare/src/client/viewer-capabilities.ts';
import { noteViewerStatusFacts, resetViewerStatus, viewerStatus } from '../../ported/packages/experimental/liveshare/src/client/viewer-status.ts';
import { readViewerContext, resetViewerContext } from './viewer-context.js';

export const name = 'liveshare-viewer-session';

/** Session list, Workspace navigation, the access snapshot, the Connection, and the locale seat. */
export const inject = ['sessions', 'uiWorkspace', 'remoteAccess', 'connection', 'locale'];

/** Which mount of this plugin currently owns the page's module-level stores. */
let pageLifecycle = 0;

function resetViewerPageState() {
  resetViewerContext();
  resetViewerCapabilities();
  resetViewerStatus();
}

/** The Relay's sign-in entry, asked to return the reader to the page (path and query) they left. */
export function viewerSignInHref(origin, basePath, page) {
  const returnTo = `${page.pathname}${page.search}`;
  return `${origin}${basePath}/__liveshare/auth/start?returnTo=${encodeURIComponent(returnTo)}`;
}

function isOwnFork(row) {
  const lineage = row?.projectionValues?.forkLineage;
  return lineage?.origin === 'fork' && lineage.authoredByViewer === true;
}

export function apply(ctx) {
  const t = ctx.locale.bind(NS);
  const lifecycle = ++pageLifecycle;
  resetViewerPageState();
  ctx.effect(() => () => {
    if (lifecycle !== pageLifecycle) return;
    resetViewerPageState();
  }, 'liveshare: release the page state with its plugin');
  let refreshContext = () => {};
  const act = (action) => {
    const target = globalThis.__DSH_LIVESHARE_VIEWER__;
    const base = target?.basePath ?? '';
    if (action === 'reload') {
      location.reload();
      return;
    }
    if (action === 'sign-in') {
      location.href = viewerSignInHref(location.origin, base, location);
      return;
    }
    if (action === 'directory') {
      location.href = `${location.origin}${base}/`;
      return;
    }
    refreshContext();
  };
  const banner = mountViewerStatusBanner(document, act, t);
  ctx.effect(() => {
    const paint = () => { banner.update(viewerStatus.getSnapshot()); };
    const stop = viewerStatus.subscribe(paint);
    const stopLocale = ctx.locale.subscribe(paint);
    paint();
    return () => {
      stop();
      stopLocale();
      banner.dispose();
    };
  }, 'liveshare: state why the page shows no Session');
  ctx.effect(
    () => installViewerPluginWarnings(document, t),
    'liveshare: name an owner-only plugin route once',
  );
  ctx.effect(
    () => installViewerRpcWarnings(ctx.get('connection'), document, t),
    'liveshare: name an owner-only RPC route once',
  );
  ctx.effect(() => {
    const state = ctx.get('connection').state;
    const note = () => {
      const current = state.getSnapshot();
      if (current === 'connected') noteViewerStatusFacts({ feedFailed: false });
      else if (current === 'disconnected') noteViewerStatusFacts({ feedFailed: true });
    };
    const stop = state.subscribe(note);
    note();
    return stop;
  }, 'liveshare: state a lost Connection as offline');
  const target = globalThis.__DSH_LIVESHARE_VIEWER__;
  ctx.effect(() => {
    const lifetime = new AbortController();
    const reads = new Set();
    const readContext = () => {
      const read = readViewerContext(target?.basePath ?? '', target?.shareId ?? '', lifetime.signal);
      reads.add(read);
      void read.finally(() => { reads.delete(read); });
      return read;
    };
    const refresh = () => { if (!document.hidden) void readContext(); };
    refreshContext = () => { void readContext(); };
    window.addEventListener('focus', refresh);
    document.addEventListener('visibilitychange', refresh);
    void readContext();
    return async () => {
      refreshContext = () => {};
      lifetime.abort();
      window.removeEventListener('focus', refresh);
      document.removeEventListener('visibilitychange', refresh);
      await Promise.all(reads);
    };
  }, 'liveshare: re-read the share when the reader returns');
  openSharedSession(ctx);
  const sessionId = target?.sessionId;
  if (sessionId === undefined || sessionId === '') return;
  const sessions = ctx.get('sessions');
  if (sessions === undefined) return;
  const syncBlocks = (follow, tracked) => {
    const snapshot = sessions.list.getSnapshot();
    const addressed = new Set([sessionId]);
    const current = Object.values(snapshot.byId).find(row => (row.retainedBy?.mainView ?? 0) > 0);
    if (current !== undefined) addressed.add(current.id);
    for (const listed of Object.keys(snapshot.byId)) {
      if (isOwnFork(snapshot.byId[listed])) addressed.add(listed);
    }
    for (const listed of addressed) {
      tracked.add(listed);
      const prompt = follow(listed);
      const conversation = sessions.scope(listed)?.get('conversation');
      if (conversation === undefined) continue;
      if (prompt.getSnapshot()) {
        conversation.blocks.set(listed, undefined);
        continue;
      }
      conversation.blocks.set(listed, {
        reason: blockReason(listed === sessionId, isOwnFork(snapshot.byId[listed]), viewerCapabilities.getSnapshot(), t),
      });
    }
  };
  ctx.effect(() => {
    const followed = new Map();
    const tracked = new Set();
    const publish = () => { syncBlocks(follow, tracked); };
    const follow = (id) => {
      const source = ctx.remoteAccess.source('session', id, 'session/prompt');
      if (!followed.has(id)) followed.set(id, source.subscribe(publish));
      return source;
    };
    const stopList = sessions.list.subscribe(publish);
    const stopCapabilities = viewerCapabilities.subscribe(publish);
    publish();
    return () => {
      stopList();
      stopCapabilities();
      for (const stop of followed.values()) stop();
      for (const listed of tracked) {
        const conversation = sessions.scope(listed)?.get('conversation');
        conversation?.blocks.set(listed, undefined);
      }
    };
  }, 'liveshare: keep the viewer composer honest');
}

function blockReason(isSource, ownFork, page, t) {
  const reason = page.reason;
  if (page.unconfirmed === true) return viewerReasonText(t, 'unconfirmed');
  if (reason !== undefined && PAGE_WIDE_REFUSALS.has(reason)) return viewerReasonText(t, reason);
  if (!isSource && ownFork) return viewerReasonText(t, reason ?? 'fork-not-permitted');
  if (isSource && page.mode === 'write') return t('viewer.writeUnavailableNote');
  return t('viewer.readonlyNote');
}
