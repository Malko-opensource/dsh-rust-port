// Port of packages/experimental/webworker-runtime/src/client/index.ts: the page half a deployment needs to reach a
// worker-hosted harness. Pre-Cordis glue, NOT a client plugin: it has no `apply`/`inject`, registers no slots and
// does not belong in the packaged-module catalog. The non-React helpers are reused from the generator's output
// (source-chooser.ts, text-viewer.ts, fixture-manifest.ts, apply-injections.js); WorkerTunnel is client.js here,
// with the page half of package-assets.ts (package-assets.js). Transport frame types are type-only.
import { applyIndexInjections } from '../../client-modules/packages/experimental/webworker-runtime/src/client/apply-injections.js';
import { choosePreviewSource } from '../../ported/packages/experimental/webworker-runtime/src/client/source-chooser.ts';
import { PREVIEW_FIXTURE_MANIFEST_FILE } from '../../ported/packages/experimental/webworker-runtime/src/fixture-manifest.ts';
import { WorkerTunnel } from './client.js';

export { WorkerTunnel } from './client.js';

export { applyIndexInjections } from '../../client-modules/packages/experimental/webworker-runtime/src/client/apply-injections.js';
export {
  parsePreviewFixtureManifest, PREVIEW_FIXTURE_MANIFEST_FILE, PREVIEW_FIXTURE_MANIFEST_VERSION,
} from '../../ported/packages/experimental/webworker-runtime/src/fixture-manifest.ts';

/** image-layout.ts IMAGE_FILE_NAME (emitted as Rust data only): the packed base image leaf name beside the page. */
export const IMAGE_FILE_NAME = 'vfs-image.tar.gz';

function bootReadyGate() {
  return globalThis.__DSH_BOOT_READY__ ??= Promise.withResolvers();
}

/** Install the page boot barrier before an asynchronous source chooser waits for user input. */
function holdWorkerHostBoot() {
  const ready = bootReadyGate();
  // A chooser may remain open indefinitely; if a later connection fails before
  // the stock entry subscribes, retain the rejection without browser noise.
  void ready.promise.catch(() => {});
}

/**
 * Run the optional pre-boot source-selection stage; holds the stock shell until connectWorkerHost.
 * @returns The ordered overlays selected by the user.
 */
export async function chooseWorkerHostSource(options = {}) {
  holdWorkerHostBoot();
  const image = new URL(options.image ?? IMAGE_FILE_NAME, document.baseURI);
  const manifest = new URL(options.fixtureManifest ?? PREVIEW_FIXTURE_MANIFEST_FILE, image);
  try {
    const overlays = await choosePreviewSource(manifest);
    return { overlays };
  } catch (reason) {
    bootReadyGate().reject(reason);
    throw reason;
  }
}

/**
 * Connect a spawned host worker and complete the pre-Cordis handshake: transport global first, then the injection
 * table in order, then the boot-ready barrier settles (rejects on any failure).
 */
export async function connectWorkerHost(worker, options) {
  const ready = bootReadyGate();
  // The handshake may fail before any entry awaits the promise; this no-op
  // subscription keeps that from surfacing as an unhandled rejection.
  void ready.promise.catch(() => {});
  try {
    const tunnel = new WorkerTunnel(worker);
    tunnel.init(
      new URL(options?.image ?? IMAGE_FILE_NAME, document.baseURI).href,
      (options?.overlays ?? []).map(overlay => new URL(overlay, document.baseURI).href),
    );
    const [payload, resolveAsset] = await Promise.all([tunnel.bootPayload(), tunnel.packageAssets()]);
    globalThis.__DSH_TRANSPORT__ = {
      fetch: (input, init) => tunnel.fetch(input, init),
      openStream: (endpoint, payload, signal, uplink) => tunnel.open(endpoint, payload, signal, uplink),
      loadBundle: (url) => tunnel.loadBundle(url),
      resolveAsset,
      // The host lives in a worker this page spawned: the page owns it, so
      // the privileged surface stays reachable off loopback authorities.
      ownsHost: true,
    };
    globalThis.__DSH_FILE_UPLOAD__ = {
      fetch: (input, init) => tunnel.fetch(input, init),
    };
    await applyIndexInjections(payload.injections, src => tunnel.loadBundle(src));
    ready.resolve();
    return { worker, tunnel, loadBundle: (url) => tunnel.loadBundle(url) };
  } catch (reason) {
    ready.reject(reason);
    throw reason;
  }
}
