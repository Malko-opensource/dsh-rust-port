import {invoke} from '@tauri-apps/api/core';

export function followDesktopLanguage(locale, publish = languageId => invoke('shell_tray_language', {languageId})) {
  let active;
  let closed = false;
  let pending = Promise.resolve();
  function sync() {
    const next = locale.getSnapshot().active;
    if (next === active) return;
    active = next;
    pending = pending.then(() => {
      if (!closed) return publish(next);
    }).catch(error => console.error('Unable to update the desktop language', error));
  }
  const unsubscribe = locale.subscribe(sync);
  sync();
  return () => { closed = true; unsubscribe(); };
}


// Only explicit selection reaches this bridge. Effective language mirroring
// uses the separate tray command and never writes an automatic fallback.
export function desktopLanguagePreference(initial, save = languageId => invoke('shell_set_language_preference', {languageId})) {
  let snapshot = {value: initial === null ? {} : {preference:initial}};
  let tail = Promise.resolve();
  let latest = 0;
  const listeners = new Set();
  return {
    getSnapshot: () => snapshot,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    set(field, id) {
      if (field !== 'preference' || typeof id !== 'string') return Promise.resolve(false);
      const request = ++latest;
      const write = tail.then(async () => {
        let accepted = false;
        try {
          await save(id);
          snapshot = {value:{preference:id}};
          accepted = true;
        } catch (error) {
          console.error('Unable to save the desktop language preference', error);
        }
        if (request === latest) for (const listener of listeners) listener();
        return accepted;
      });
      tail = write.then(() => {}, () => {});
      return write;
    },
  };
}
