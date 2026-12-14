import {applyPageInjections, loadPageScript, ownGlobal, releaseRows} from './page-injections.js';

export function createReadyScope() {
  const controller = new AbortController(), releases = [];
  return {
    signal:controller.signal,
    abort:() => controller.abort(),
    own(release) {
      if (!release) return;
      if (controller.signal.aborted) release();
      else releases.push(release);
    },
    dispose() { controller.abort(); releaseRows(releases); },
  };
}

function installTransport(page, payload, scope) {
  if (page.__DSH_TRANSPORT__ !== undefined) return;
  const transport = {ownsHost:true};
  if (payload.streamBaseUrl !== undefined) transport.streamBaseUrl = payload.streamBaseUrl;
  scope.own(ownGlobal(page,'__DSH_TRANSPORT__',() => { page.__DSH_TRANSPORT__ = transport; }));
  return transport;
}

async function applyPackaged(payload, scope, page) {
  if (page.__DSH_BOOT__ !== undefined) {
    if (page.__ModuleLoader__?.mode !== 'queue') throw Error('web boot: injected Host bootstrap is incomplete');
    return; // The pre-injected Host owns its graph, queue, peer and bundles.
  }
  const {queueText, installModuleQueue} = await import('./module-queue.js');
  const {preparePackagedModules} = await import('./desktop-modules.js');
  const {applyPackagedBootTheme} = await import('./index-injections-theme.js');
  scope.signal.throwIfAborted();
  const ownedTransport = installTransport(page,payload,scope);
  const rows = payload.injections;
  const graphRows = rows.filter(row => row.kind === 'global' && row.name === '__DSH_BOOT__');
  if (graphRows.length !== 1 || graphRows[0] !== rows.at(-1)) throw Error('desktop web: packaged injection table has no final graph');
  const graph = graphRows[0].value;
  const batches = graph.batches.filter(batch => batch.phase === 'bootstrap').map(batch => batch.url);
  let prepared, loaded = 0;
  for (const row of rows) {
    scope.signal.throwIfAborted();
    if (row.kind === 'script' && row.placement === 'head' && row.text === queueText) {
      if (prepared || page.__ModuleLoader__ !== undefined) throw Error('desktop web: unexpected packaged registration queue');
      scope.own(ownGlobal(page,'__ModuleLoader__',() => installModuleQueue(page)));
      prepared = preparePackagedModules(page,graph,page.__ModuleLoader__,ownedTransport,scope.signal);
      scope.own(prepared.dispose);
    } else if (row.kind === 'script-src') {
      if (!prepared || row.placement !== 'head' || row.src !== batches[loaded])
        throw Error('desktop web: unexpected packaged bootstrap script '+row.src);
      await prepared.loadBootstrap(row.src);
      loaded++;
    } else if (row === graphRows[0]) {
      if (!prepared || loaded !== batches.length) throw Error('desktop web: incomplete packaged bootstrap');
      scope.own(await applyPageInjections([row],undefined));
    } else if (row.kind === 'style' || row.kind === 'script-preload') {
      scope.own(await applyPageInjections([row],undefined));
    } else if (row.kind !== 'script' || !applyPackagedBootTheme(row,page)) {
      throw Error('desktop web: unsupported packaged injection '+row.kind);
    }
  }
}

export async function startDesktopReady(desktop, gate, applyInjections, scope, page = window) {
  const {signal} = scope;
  const stopped = Promise.withResolvers();
  const cancel = () => {
    gate.reject(signal.reason);
    stopped.resolve();
  };
  if (signal.aborted) { cancel(); return; }
  signal.addEventListener('abort',cancel,{once:true});
  let failed = false;
  try {
    const payload = await Promise.race([desktop.ready(),stopped.promise]);
    if (signal.aborted) return;
    if (payload.carrier === 'packaged') {
      await applyPackaged(payload,scope,page);
    } else {
      installTransport(page,payload,scope);
      const load = Object.assign(src => loadPageScript(src,scope), {signal});
      scope.own(await applyInjections(payload.injections,load));
    }
    if (!signal.aborted) gate.resolve();
  } catch (error) {
    if (signal.aborted) return;
    gate.reject(error);
    failed = true;
  } finally {
    signal.removeEventListener('abort',cancel);
    if (failed) scope.dispose();
  }
}
