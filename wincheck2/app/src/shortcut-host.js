import {parseShortcutDefinitions,parseShortcutEdit} from './ported/packages/client/shortcuts/src/configuration.js';
import {invoke} from '@tauri-apps/api/core';
import {shortcutChangeListeners} from './shell/electron-cleanup.js';

// Install the event subscription before the first call which can publish a snapshot.
export function createDesktopShortcuts(keyboard) {
  const changes=shortcutChangeListeners();
  let disposed=false;
  // Every native snapshot producer also waits for this registration below.
  void changes.ready().catch(e=>console.error('Shortcut subscription failed',e));
  async function request(command,args) {
    await Promise.all([changes.ready(),keyboard?.ready()]);
    if (disposed) throw Error('Desktop shortcuts closed');
    return invoke(command,args);
  }
  let recordQueue=Promise.resolve(), confirmedRecording=false, entering=0;
  function recording(active) {
    if (active === true) { entering++; keyboard?.setRecording(true); }
    const next=recordQueue.then(async () => {
      try {
        await request('shortcuts_recording',{active});
        confirmedRecording=active;
      } finally {
        if (active === true) entering--;
        if (!disposed) keyboard?.setRecording(entering > 0 || confirmedRecording);
      }
    });
    recordQueue=next.catch(()=>{});
    return next;
  }
  const api = Object.freeze({
    get: async definitions => request('shortcuts_get',{definitions:parseShortcutDefinitions(definitions)}),
    edit: async (edit,revision) => request('shortcuts_edit',{edit:parseShortcutEdit(edit),revision}),
    recording,
    subscribe(listener) {
      const off=changes.subscribe(listener);
      void changes.ready().catch(e=>console.error('Shortcut subscription failed',e));
      return off;
    }
  });
  return {api, dispose() {
    disposed = true;
    void changes.close().catch(e=>console.error('Shortcut cleanup failed',e));
  }};
}

