import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';

// Original preload-app.ts `updates.channels`: the shell-owned update channel
// selection. Choices persist natively; every window receives the new state.
export function desktopUpdateChannels() {
  const listeners = new Set();
  let subscription;
  const subscribe = () => subscription ??= listen('dsh-desktop:updates-channel-changed', ({payload}) => {
    for (const listener of [...listeners]) if (listeners.has(listener)) listener(payload);
  }, {target: {kind: 'Webview', label: 'main'}}).catch(error => {
    subscription = undefined;
    console.error('Desktop update channel subscription failed', error);
  });
  return {
    api: Object.freeze({
      get: () => invoke('shell_update_channel'),
      set: channel => invoke('shell_update_channel_set', {channel}),
      subscribe(listener) {
        const handle = state => listener(state);
        listeners.add(handle);
        void subscribe();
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
