(function (token) {
  if (window !== window.top || !["/", "/index.html"].includes(location.pathname)) return;
  const invoke = window.__TAURI_INTERNALS__.invoke.bind(window.__TAURI_INTERNALS__);
  const owner = {token, documentId: window.__DSH_BOOT_DOCUMENT_ID__ ?? ""};
  let resize = Promise.resolve();
  Object.defineProperty(window, "dshOnboarding", {value: Object.freeze({
    hasApiKey: () => invoke("shell_onboarding_api_key", owner),
    setActive: active => { resize = resize.then(() => invoke("shell_onboarding_active", {...owner, active})).catch(console.error); },
  })});
})
