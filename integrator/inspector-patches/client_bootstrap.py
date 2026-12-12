from multi import diff_one, write

register = diff_one('app/src/experimental/inspector/register.js', [
('''import { publishCordisTree } from '../../client-modules/packages/experimental/inspector/src/client/inspection/cordis.js';''',
 '''import { invoke, isTauri } from '@tauri-apps/api/core';
import { publishCordisTree } from '../../client-modules/packages/experimental/inspector/src/client/inspection/cordis.js';'''),
('''  async readBootstrap() {
    let response;''', '''  async readBootstrap() {
    if (isTauri() && window === window.top) return this.readNativeBootstrap();
    let response;'''),
('''  connectionFailed(error) {''', '''  // The packaged desktop has no WebServer. The native Host answers the same ready-aware request:
  // `experimental_inspector_bootstrap` settles once the Host is ready, and null stands for the route's 503.
  // Disposal aborts the wait as it aborted the pinned fetch: the command cannot be cancelled, so the session
  // stops waiting for it (its late answer is dropped) and dispose() is not held until the Host is ready.
  async readNativeBootstrap() {
    const signal = this.lifetime.signal;
    let value;
    try {
      signal.throwIfAborted();
      value = await new Promise((resolve, reject) => {
        const abort = () => { reject(signal.reason); };
        signal.addEventListener('abort', abort, { once: true });
        invoke('experimental_inspector_bootstrap').then(resolve, reject)
          .finally(() => { signal.removeEventListener('abort', abort); });
      });
    } catch (error) {
      this.connectionFailed(error);
      return;
    }
    if (value === null) {
      this.connectionFailed(new Error('Inspector bootstrap failed: HTTP 503'));
      return;
    }
    await this.replace(parseInspectorClientBootstrap(value));
  }
  connectionFailed(error) {'''),
])
write('09b-client-inspector-bootstrap.patch', [register])

faces = diff_one('tools/packaged-modules.mjs', [
("""  ['ui-sidebar-browser','sidebarBrowser','sidebar-browser-plugin.js'],
];""", """  ['ui-sidebar-browser','sidebarBrowser','sidebar-browser-plugin.js'],
  ['experimental/inspector','inspector','experimental/inspector/register.js','packages/experimental/inspector'],
];"""),
])
write('09c-packaged-inspector-face.patch', [faces])
