// Generated from the pinned isolated welcome preload.
(function (token, origin, locale, windows) {
  if (window.top !== window || location.origin !== origin || location.pathname !== "/welcome.html" || location.search || location.hash) return;
  Object.freeze(locale.messages);
  const resolveDesktopLocale = () => locale;
  const WELCOME_IPC = {"saveApiKey":"dsh-welcome:save-api-key","analytics":"dsh-welcome:analytics","analyticsEnabled":"dsh-welcome:analytics-enabled","skip":"dsh-welcome:skip","start":"dsh-welcome:start","cancel":"dsh-welcome:cancel","copyLink":"dsh-welcome:copy-link","state":"dsh-welcome:state","takeNotice":"dsh-welcome:take-notice"};
  const listeners = new Set();
  const invoke = window.__TAURI_INTERNALS__.invoke.bind(window.__TAURI_INTERNALS__);
  const call = async (channel, ...args) => {
    const result = await invoke("welcome_action",{token,channel,args});
    if (result === null && [WELCOME_IPC.takeNotice,WELCOME_IPC.skip,WELCOME_IPC.copyLink].includes(channel)) return undefined;
    return result;
  };
  const ipcRenderer = {invoke:call, on:(_channel, fn) => listeners.add(fn), removeListener:(_channel, fn) => listeners.delete(fn)};
  Object.defineProperty(window,WELCOME_IPC.state, {value: value => { for (const fn of [...listeners]) fn(undefined, value); }});
function createListenerOwner(register, lifetime) {
  const callbacks = new Set();
  let active = !lifetime?.aborted;
  let opening;
  let admission;
  let remove;
  let closing;

  function publish(...payload) {
    if (!active) return;
    // EventEmitter snapshots its listeners before invoking the first one.
    for (const fn of [...callbacks]) {
      if (!active) break;
      fn(...payload);
    }
  }

  function subscribe(listener) {
    if (!active) return () => {};
    // Repeated subscriptions of the same public function are independent.
    const receive = (...payload) => listener(...payload);
    callbacks.add(receive);
    return () => { callbacks.delete(receive); };
  }

  function ready() {
    if (!active) return Promise.reject(new Error('Preload event owner closed'));
    if (opening) return admission;
    let resolve, reject;
    const pending = new Promise((yes, no) => { resolve = yes; reject = no; });
    opening = pending;
    admission = pending.then(() => {
      if (!active) throw new Error('Preload event owner closed');
    });
    const readyResult = admission;
    function failed(error) {
      if (active && opening === pending) opening = undefined;
      reject(error);
    }
    function acquired(dispose) {
      if (typeof dispose !== 'function') {
        failed(new TypeError('Event source returned no disposer'));
        return;
      }
      remove = dispose;
      resolve();
    }
    try {
      const result = register(publish);
      if (typeof result === 'function') acquired(result);
      else Promise.resolve(result).then(acquired, failed);
    } catch (error) { failed(error); }
    return readyResult;
  }

  function close() {
    if (closing) return closing;
    active = false;
    callbacks.clear();
    lifetime?.removeEventListener('abort', revoke);
    // Even a synchronous reentry into close() from register() joins the same
    // acquisition. Failed registrations have no native handle to release.
    closing = Promise.resolve(opening).then(() => {
      const dispose = remove;
      remove = undefined;
      if (dispose) return dispose();
    }, () => {});
    return closing;
  }
  function revoke() {
    // The owner can await close() to observe an unlisten failure after abort.
    void close().catch(() => {});
  }
  if (active) lifetime?.addEventListener('abort', revoke, {once:true});
  return {subscribe, ready, close};
}
const welcomeStateListeners = createListenerOwner(deliver => {
  const receive = (_event, value) => deliver(value);
  listeners.add(receive);
  return () => { listeners.delete(receive); };
});
void welcomeStateListeners.ready().catch(() => {});
window.addEventListener?.("pagehide", () => { void welcomeStateListeners.close(); }, {once:true});
const api = {
    ...resolveDesktopLocale(locale),
    analytics: async (eventName, attributes) => {
        if (await api.analyticsEnabled())
            await ipcRenderer.invoke(WELCOME_IPC.analytics, eventName, attributes);
    },
    analyticsEnabled: () => call(WELCOME_IPC.analyticsEnabled),
    takeNotice: () => ipcRenderer.invoke(WELCOME_IPC.takeNotice),
    startSignIn: () => ipcRenderer.invoke(WELCOME_IPC.start),
    cancelSignIn: (id) => ipcRenderer.invoke(WELCOME_IPC.cancel, id),
    copySignInLink: (id) => ipcRenderer.invoke(WELCOME_IPC.copyLink, id),
    onAccountState: (listener) => { return welcomeStateListeners.subscribe((payload0) => { listener(payload0); }); },
    saveApiKey: (value) => call(WELCOME_IPC.saveApiKey, value),
    skip: () => call(WELCOME_IPC.skip),
};
  Object.defineProperty(window,"dshWelcome",{value:Object.freeze(api)});
  if (windows) document.addEventListener("DOMContentLoaded", () => {
    const chrome = document.createElement("div"); chrome.className = "native-welcome-caption";
    for (const [action, label] of [["minimize","Minimize"],["maximize","Maximize"],["close",locale.messages.closePage]]) {
      const button = document.createElement("button"); button.type = "button"; button.className = "caption-"+action;
      button.setAttribute("aria-label", label); button.disabled = action === "maximize";
      button.addEventListener("click", () => void call("window-"+action).catch(()=>{})); chrome.append(button);
    }
    document.body.append(chrome);
    document.addEventListener("pointerdown", event => { if (event.isTrusted && event.button === 0 && event.target instanceof Element && event.target.closest(".titlebar")) void call("window-drag").catch(()=>{}); });
  }, {once:true});
})
