import * as modulePlugin from './client-modules/packages/client/modules/src/client/index.js';
import {openModules} from './injected-modules.js';
import {installModuleQueue, modulesId} from './module-queue.js';
import {packageIds, packagedImports, packagedMetadata} from './packaged-module-catalog.js';
import {packagedHostConnection} from './host-stream.js';
import {createNativePage} from './native-browser-page.js';

const prepared = new WeakMap();

function packagedTransport(boot, queue, page, ownedTransport, signal) {
  const routes = new Map(boot.entries.map(row => [row.url,[row.id]]));
  for (const batch of boot.batches) routes.set(batch.url,batch.entries);
  const registered = new Set(queue.pendingQueue.filter(entry => entry.chunk === undefined).map(entry => entry.id));
  return async url => {
    signal?.throwIfAborted();
    const ids = routes.get(url);
    if (!ids) throw Error('Unknown packaged client bundle '+url);
    const loaded = await Promise.all(ids.map(async id => {
      if (registered.has(id)) return;
      const load = id === modulesId ? async () => modulePlugin : packagedImports.get(id);
      if (!load) throw Error('Missing packaged client module '+id);
      const face = await load();
      const ownsHost = [page.__DSH_TRANSPORT__, globalThis.__DSH_TRANSPORT__]
        .every(peer => peer === undefined || peer === ownedTransport);
      if (id === packageIds.connection && ownsHost)
        return {...face, ...packagedHostConnection(face)};
      if (id === packageIds.fileUpload && ownsHost)
        return {...face, apply:face.applyPackaged};
      if (id === packageIds.sidebarBrowser)
        return {...face, apply:ctx => face.apply(ctx, createNativePage)};
      return face;
    }));
    signal?.throwIfAborted();
    // A batch and a single-row request may await the same ESM import.
    for (const [index, id] of ids.entries()) {
      if (registered.has(id)) continue;
      const meta=packagedMetadata.get(id);
      queue.load({id, factory:() => loaded[index], ...(meta && {meta})});
      registered.add(id);
    }
  };
}

// Only the ordered native ready table can bind an already-injected graph to packaged code.
export function preparePackagedModules(page, boot, queue, ownedTransport, signal) {
  const manifest = modulePlugin.parseBootManifest(boot);
  if (!manifest.modules.some(row => row.id === modulesId)) throw Error('Missing bootstrap module '+modulesId);
  const state = {boot, queue, load:packagedTransport(boot,queue,page,ownedTransport,signal)};
  prepared.set(page,state);
  const bootstrap = new Set(boot.batches.filter(batch => batch.phase === 'bootstrap').map(batch => batch.url));
  return {
    async loadBootstrap(src) {
      if (!bootstrap.has(src)) throw Error('Unknown packaged bootstrap batch '+src);
      await state.load(src);
    },
    dispose() { if (prepared.get(page) === state) prepared.delete(page); },
  };
}

export async function startDesktopModules(page, readNativeGraph) {
  const preparation = prepared.get(page);
  const bound = preparation && preparation.boot === page.__DSH_BOOT__ && preparation.queue === page.__ModuleLoader__;
  const native = Boolean(bound || (page.__DSH_BOOT__ === undefined && typeof readNativeGraph === 'function'));
  const ownsQueue = native && page.__ModuleLoader__ === undefined;
  const queue = ownsQueue ? installModuleQueue(page) : page.__ModuleLoader__;
  if (!queue) throw Error('web boot: window.__ModuleLoader__ bootstrap facade is missing');
  const retire = () => {
    if (ownsQueue && page.__ModuleLoader__ === queue) delete page.__ModuleLoader__;
  };
  try {
    if (queue.mode !== 'queue') throw Error('client-modules: create called after module-system boot');
    let modules;
    if (bound) {
      modules = openModules(page, {loadBundle:page.__DSH_TRANSPORT__?.loadBundle ?? preparation.load});
    } else if (native) {
      const boot = await readNativeGraph();
      const manifest = modulePlugin.parseBootManifest(boot);
      if (!manifest.modules.some(row => row.id === modulesId)) throw Error('Missing bootstrap module '+modulesId);
      if (!queue.pendingQueue.some(entry => entry.id === modulesId && entry.chunk === undefined))
        queue.load({id:modulesId, factory:() => modulePlugin});
      const transport = page.__DSH_TRANSPORT__;
      modules = openModules({__DSH_BOOT__:boot,__ModuleLoader__:queue,__DSH_TRANSPORT__:transport}, {
        loadBundle:transport?.loadBundle ?? packagedTransport(boot,queue,page),
      });
    } else {
      modules = openModules(page);
    }
    let disposing;
    return {native, modules, dispose() {
      return disposing ??= Promise.resolve().then(() => modules.dispose()).finally(retire);
    }};
  } catch (error) {
    retire();
    throw error;
  }
}
