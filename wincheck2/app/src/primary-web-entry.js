import {BootPage} from './ported/packages/client/web/src/boot-page.ts';
export {applyPageInjections as applyIndexInjections} from './page-injections.js';

// The boot page precedes the larger Svelte module graph on a cold WebView.
export class AppWebEntry {
  constructor(container) {
    this.container = container;
    this.page = new BootPage(container);
  }
  async run(onFailure) {
    // AppWebEntry consumes the rejection when the Svelte graph arrives.
    void globalThis.__DSH_BOOT_READY__?.promise.catch(() => {});
    try {
      const {createDesktopEntry} = await import('./main.js');
      if (this.retired) return;
      this.entry = createDesktopEntry(this.container,this.page);
      await this.entry.run(onFailure);
    } catch (error) {
      if (this.retired) return;
      console.error(error);
      if (onFailure) onFailure(error);
      else this.page.fail(error instanceof Error ? error.message : String(error));
    }
  }
  dispose() {
    if (this.retired) return this.disposal;
    this.retired = true;
    if (this.entry) this.disposal = this.entry.dispose();
    else this.page.dispose();
    return this.disposal;
  }
}
