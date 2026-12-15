import {tabSeats} from './guide-slots.js';
import {invoke, isTauri} from '@tauri-apps/api/core';
import {syncNativeTheme} from './native-theme.js';
import {desktopLanguagePreference,followDesktopLanguage} from './desktop-language.js';
import {parseLocaleBootstrap} from './ported/packages/client/locale/src/client/bootstrap.ts';
import { createProductKeyboard } from './product-keyboard.js';
import { connectDesktopServices } from './desktop-services.js';
import DirectoryFlow from './DirectoryFlow.svelte';
import { installDesktopBrowser,documentPlatform } from './browser-host.js';
import {AppWebEntry} from './client-startup.js';
import {startDesktopModules} from './desktop-modules.js';
import {packageIds} from './packaged-module-catalog.js';
import { rootName } from './root-slot-contract.js';
import WorkspacePicker from './WorkspacePicker.svelte';

export function registerDesktopWorkspace(scope, sidebarSource, manifest) {
  const slots = scope.slots;
  const flowSlot = 'sidebar.workspaces.directoryFlow';
  if (manifest.plugins.some(row=>row.id===packageIds.layout)) return;
  slots.register({
    name: rootName,
    children: { [flowSlot]: {kind:'single',scope:'root'}, 'shell.overlay': {kind:'list',scope:'root'}, ...tabSeats },
    inject: () => ({commandContext:scope, sidebarSource, slotHost:slots.hostFace(),
      fallbackSprite:!manifest.plugins.some(row => row.id === packageIds.theme)}),
  }, WorkspacePicker);
  slots.register({name:flowSlot}, DirectoryFlow);
}

export function createDesktopEntry(container, page) {
  let loaded;
  const desktop = isTauri() && window === window.top;
  let platformRequest;
  const readPlatform = () => platformRequest ??= documentPlatform();
  return new AppWebEntry(container, {
    page,
    async createModules() {
      let readGraph;
      if (desktop && globalThis.dshDesktopBoot === undefined && window.__DSH_BOOT__ === undefined && await readPlatform() !== 'win32') {
        readGraph = () => invoke('shell_module_bootstrap');
      }
      loaded = await startDesktopModules(window,readGraph);
      return loaded.modules;
    },
    async prepareContext(ctx, modules) {
      if (!desktop) return;
      let themeUpdates = Promise.resolve();
      ctx.effect(() => syncNativeTheme(value => {
        themeUpdates = themeUpdates.then(() => invoke('shell_native_theme', {value}))
          .catch(error => console.error('Unable to update the desktop appearance', error));
      }), 'desktop: theme');
      const keyboard = createProductKeyboard(window);
      const platform = await readPlatform();
      ctx.effect(() => installDesktopBrowser(keyboard,platform),'desktop: browser');
      // An injected Host supplies its own workspace, locale and root plugins.
      if (!loaded.native) return;
      const initial = platform === 'win32' ? parseLocaleBootstrap(await invoke('shell_startup_language')) : undefined;
      connectDesktopServices(ctx, undefined, keyboard, initial,
        (scope,sidebar) => registerDesktopWorkspace(scope,sidebar,modules.manifest),
        initial === undefined ? undefined : desktopLanguagePreference(initial.preference));
      if (platform === 'win32') ctx.effect(() => followDesktopLanguage(ctx.locale),'desktop: language');
    },
    disposeModules() { return loaded?.dispose(); },
  });
}
