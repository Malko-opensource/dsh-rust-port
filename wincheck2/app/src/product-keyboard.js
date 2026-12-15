import {listen} from '@tauri-apps/api/event';
import {channels} from './shortcut-ipc.js';
import {focusedNativeBrowser,subscribeNativeBrowserKeys} from './native-browser-focus.js';
import {invoke} from '@tauri-apps/api/core';
import {createMainKeyRouter} from './main-key-router.js';
import {bindingKey} from './ported/packages/client/shortcuts/src/binding.js';
import {observeComposition} from './shortcut-primitives.js';

// The accelerator decision must finish before a focused control receives the key.
// No listener is installed on another window, iframe or an external document.
export function createProductKeyboard(window) {
  const listeners = new Set();
  const router = createMainKeyRouter();
  let service, recording = false, detach = () => {}, subscription, disposed = false;
  function notify(packet) {
    if (disposed || !service || recording || !revision || packet.revision !== revision) return;
    if (packet.kind === 'webview' && !focusedNativeBrowser(window,packet.frameName)) return;
    if (packet.kind === 'iframe') {
      const frame=window.document.activeElement;
      if (!(frame instanceof window.HTMLIFrameElement) || !frame.isConnected || !packet.frameName ||
          frame.name !== packet.frameName || !frame.matches('iframe[data-sidebar-browser-frame], iframe[data-html-preview]')) return;
    }
    for (const listener of [...listeners]) if (listeners.has(listener)) listener(packet);
  }
  const releaseNativeKeys = subscribeNativeBrowserKeys(window, notify);
  function ready() {
    if (disposed) return Promise.reject(Error('Desktop keyboard closed'));
    subscription ??= listen(channels.shortcutsInput,({payload})=>notify(payload),{
      target:{kind:'Webview',label:'main'}
    }).catch(error=>{subscription=undefined; throw error;});
    return subscription;
  }
  let keys = new Set(), revision;
  const api = Object.freeze({
    subscribe(listener) {
      const callback = input => listener(input);
      listeners.add(callback);
      return () => { listeners.delete(callback); };
    },
    closeWindow: revision => invoke('shortcuts_close_window',{revision})
  });
  function install(platform) {
    if (!['win32','darwin'].includes(platform)) return;
    const doc = window.document, composition = observeComposition(doc);
    const reset = () => router.reset();
    const key = event => {
      if (!event.isTrusted || !service || !doc.hasFocus()) return;
      const startingRevision = revision;
      const packet = router.route({
        defaultPrevented:event.defaultPrevented,
        preventDefault() { event.preventDefault(); event.stopImmediatePropagation(); }
      }, {
        type:event.type === 'keydown' ? 'keyDown' : 'keyUp', code:event.code, key:event.key,
        control:event.ctrlKey, alt:event.altKey, shift:event.shiftKey, meta:event.metaKey,
        isComposing:composition.guards(event), isAutoRepeat:event.repeat,
        modifiers:event.getModifierState('AltGraph') ? ['altgr'] : []
      },doc,startingRevision,recording,keys,true);
      if (!packet) return;
      queueMicrotask(() => {
        if (!service || startingRevision !== revision || !doc.hasFocus()) return;
        notify(packet);
      });
    };
    window.addEventListener('keydown',key,true);
    window.addEventListener('keyup',key,true);
    window.addEventListener('blur',reset);
    detach=() => {
      window.removeEventListener('keydown',key,true);
      window.removeEventListener('keyup',key,true);
      window.removeEventListener('blur',reset);
      composition.dispose();
      reset();
    };
  }
  function connect(commands) {
    service=commands;
    const changed=() => {
      const snapshot=commands.config.getSnapshot();
      const rows=commands.catalog.getSnapshot();
      revision=snapshot.status === 'loading' || !rows.length ? undefined : snapshot.revision;
      keys=new Set(rows.filter(row=>row.binding && !row.issue && !row.conflicts.length).map(row=>bindingKey(row.binding)));
    };
    const off=commands.catalog.subscribe(changed);
    changed();
    return () => {off(); keys.clear(); revision=undefined; service=undefined; router.reset();};
  }
  return {api, install, connect, ready, setRecording(value) { if (recording !== value) router.reset(); recording=value; },
    dispose() {
      disposed=true; releaseNativeKeys(); detach(); listeners.clear(); service=undefined;
      void subscription?.then(stop=>stop()).catch(e=>console.error('Keyboard cleanup failed',e));
    }};
}

