import { desktopFileDrag } from './desktop-file-drag.js';
import {pickDirectory} from './desktop.js';
import { createProductKeyboard } from './product-keyboard.js';
import { createDesktopShortcuts } from './shortcut-host.js';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { createDesktopBrowserBridge } from './browser-bridge.js';
import { DESKTOP_IPC } from './browser-ipc.js';
import { desktopFileActions } from './desktop-file-actions.js';
import { desktopUpdateChannels } from './desktop-update-channel.js';

// Tauri transports JSON. Code units also preserve a non-scalar workspace path.
const units = value => typeof value === 'string'
  ? Array.from({length: value.length}, (_, i) => value.charCodeAt(i)) : null;

export async function documentPlatform() {
  return isTauri() && window === window.top ? invoke('shortcuts_platform') : undefined;
}

function configurationUpdates() {
  const listeners = new Set();
  const channels = desktopUpdateChannels();
  const status = () => invoke('shell_update_status');
  const publish = value => {
    for (const listener of [...listeners]) listener(value);
  };
  const subscription = listen('desktop:update-presentation', ({payload}) => publish(payload),
    {target: {kind: 'Webview', label: 'main'}});
  void subscription.catch(error => console.error('Desktop update status subscription failed', error));
  return {
    api: Object.freeze({
      channels: channels.api,
      status,
      subscribe(listener) {
        listeners.add(listener);
        return () => listeners.delete(listener);
      },
      async open() {
        await invoke('shell_update_open');
        publish(await status());
      }
    }),
    dispose() {
      listeners.clear();
      channels.dispose();
      void subscription.then(unlisten => unlisten()).catch(() => {});
    }
  };
}

export function installDesktopBrowser(keyboard = createProductKeyboard(window), platform) {
  if (!isTauri() || window !== window.top) return () => {};
  let callback;
  let subscription;
  let disposed = false;
  function subscribe() {
    if (!subscription) {
      subscription = listen(DESKTOP_IPC.browserOpenRequested, ({payload}) => {
        if (!disposed) callback(undefined, payload);
      }, {target: {kind: 'Webview', label: 'main'}}).catch(error => {
        subscription = undefined;
        throw error;
      });
    }
    return subscription;
  }
  /** @type {import('./client-modules/packages/client/ui-sidebar-browser/src/types.js').DesktopBrowserBridge} */
  const browser = createDesktopBrowserBridge({
    on(name, listener) {
      if (name !== DESKTOP_IPC.browserOpenRequested || callback) throw Error('Unexpected browser event');
      callback = listener;
      void subscribe().catch(error => console.error('Desktop browser event subscription failed', error));
    },
    async invoke(name, value) {
      if (name === DESKTOP_IPC.browserRelease) return invoke('browser_release', {lease: units(value)});
      if (name !== DESKTOP_IPC.browserAcquire || disposed) throw Error('Unknown browser operation');
      await subscribe();
      if (disposed) throw Error('Desktop browser closed');
      const result = await invoke('browser_acquire', {workspace: units(value)});
      if (disposed) {
        await invoke('browser_release', {lease: units(result.lease)});
        throw Error('Desktop browser closed');
      }
      return result;
    }
  });
  const previous = document.documentElement.dataset.platform;
  if (platform) { document.documentElement.dataset.platform=platform; keyboard.install(platform); }
  const shortcuts = createDesktopShortcuts(keyboard);
  // The update feed, its dialog and channel switching exist on Windows only;
  // elsewhere Settings gets no update carrier rather than a partial one.
  const updates = platform === 'win32' ? configurationUpdates() : undefined;
  const carrier = Object.freeze({protocolVersion: 1, shortcuts:shortcuts.api, keyboard:keyboard.api,
    browser: Object.freeze(browser), fileActions: desktopFileActions, ...(platform === 'win32' && {
      fileDrag: desktopFileDrag, updates: updates.api, deviceInfo: () => invoke('shell_device_info'),
    })});
  const picker=Object.freeze({pick:pickDirectory});
  const previousPicker=Object.getOwnPropertyDescriptor(globalThis,'__DSH_DIRECTORY_PICKER__');
  Object.defineProperty(globalThis,'__DSH_DIRECTORY_PICKER__',{value:picker,configurable:true});
  Object.defineProperty(globalThis, 'dshDesktop', {value: carrier, configurable: true});
  return () => {
    if (disposed) return;
    disposed = true;
    updates?.dispose();
    shortcuts.dispose();
    keyboard.dispose();
    if (platform && document.documentElement.dataset.platform === platform) {
      if (previous === undefined) delete document.documentElement.dataset.platform;
      else document.documentElement.dataset.platform=previous;
    }
    if (globalThis.__DSH_DIRECTORY_PICKER__ === picker) {
      if (previousPicker) Object.defineProperty(globalThis,'__DSH_DIRECTORY_PICKER__',previousPicker);
      else delete globalThis.__DSH_DIRECTORY_PICKER__;
    }
    if (globalThis.dshDesktop === carrier) delete globalThis.dshDesktop;
    void subscription?.then(unlisten => unlisten()).catch(error => console.error('Desktop browser event cleanup failed', error));
  };
}

