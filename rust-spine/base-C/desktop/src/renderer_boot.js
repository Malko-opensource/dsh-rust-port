(function (token, origin, initialize) {
  if (window !== window.top || location.origin !== origin) return;
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  window["__DSH_BOOT_READY__"] = {promise, resolve, reject};
  const documentId = Array.from(crypto.getRandomValues(new Uint8Array(16)), x => x.toString(16).padStart(2, "0")).join("");
  Object.defineProperty(window, "__DSH_BOOT_DOCUMENT_ID__", {value: documentId});
  const invoke = window.__TAURI_INTERNALS__.invoke.bind(window.__TAURI_INTERNALS__);
  const report = (message, preload) => invoke("shell_boot_failed", {token, documentId, message, preload});
  Object.defineProperty(window, "dshDesktopBoot", {value: Object.freeze({
    ready: () => invoke("shell_boot_ready", {token, documentId}),
    failed: message => report(message, false),
  })});
  try { initialize(); } catch (error) {
    void report(error instanceof Error ? error.message : String(error), true).catch(console.error);
  }
})
