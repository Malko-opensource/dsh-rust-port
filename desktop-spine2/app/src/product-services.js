import {SyncedConfigEntry} from './client-modules/packages/client/modules/src/client/synced-config.js';
import {Context} from './ported/vendor/cordis/src/index.js';
import {connectDesktopServices, installDesktopServices} from './desktop-services.js';
import * as resources from './client-modules/packages/client/resources/src/client/index.js';
import * as entryCustomization from './entry-customization.js';
import * as browser from './sidebar-browser-plugin.js';
import {createNativePage} from './native-browser-page.js';
import Shortcuts from './ported/packages/client/shortcuts/src/client/index.js';

// Standalone slot consumers may own a Cordis context without a desktop boot manifest.
export function installProductServices(slots, keyboard, bootstrap, loaded) {
  if (loaded) return installDesktopServices(slots, keyboard, bootstrap, loaded);
  const ctx = new Context();
  const sidebar = connectDesktopServices(ctx, slots, keyboard, bootstrap);
  const fibers = [
    ctx.plugin(Shortcuts, {stopSequenceMs:new SyncedConfigEntry({}).activate().stopSequenceMs}),
    ctx.plugin(resources),
    ctx.plugin(entryCustomization),
    ctx.plugin({...browser, apply:scope => browser.apply(scope, createNativePage)}),
  ];
  return {
    ctx, get sidebar() { return sidebar.getSnapshot(); },
    ready:() => Promise.all(fibers),
    dispose:() => ctx.fiber.dispose(),
  };
}
