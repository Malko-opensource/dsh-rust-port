import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';

const owner = () => ({documentId: window.__DSH_BOOT_DOCUMENT_ID__ ?? ''});

// Original preload-app.ts `updates.channels`: the shell-owned update channel
// selection. Choices persist natively; every window receives the new state.
// Electron registers listeners synchronously; here reads and choices wait for
// the pending registration so no change can be published before it is heard,
// and a failed registration rejects them instead of failing silently.
export function desktopUpdateChannels() {
  const listeners = new Set();
  let subscription;
  const subscribe = () => {
    if (subscription === undefined) {
      subscription = listen('dsh-desktop:updates-channel-changed', ({payload}) => {
        for (const listener of [...listeners]) if (listeners.has(listener)) listener(payload);
      }, {target: {kind: 'Webview', label: 'main'}});
      subscription.catch(() => { subscription = undefined; });
    }
    return subscription;
  };
  const registered = async () => { if (listeners.size > 0) await subscribe(); };
  return {
    api: Object.freeze({
      get: async () => { await registered(); return invoke('shell_update_channel', owner()); },
      set: async channel => { await registered(); return invoke('shell_update_channel_set', {...owner(), channel}); },
      subscribe(listener) {
        const handle = state => listener(state);
        listeners.add(handle);
        subscribe().catch(error => console.error('Desktop update channel subscription failed', error));
        return () => { listeners.delete(handle); };
      }
    }),
    dispose() {
      listeners.clear();
      void subscription?.then(unlisten => unlisten?.()).catch(() => {});
      subscription = undefined;
    }
  };
}
