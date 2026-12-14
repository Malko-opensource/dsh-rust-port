(function (token) {
  // Original preload-windows.ts syncWindowsAppearance, without the frameless
  // titlebar marker: the port keeps the native caption and only colors it.
  if (window !== window.top || !["/", "/index.html"].includes(location.pathname)) return;
  const invoke = window.__TAURI_INTERNALS__.invoke.bind(window.__TAURI_INTERNALS__);
  const install = () => {
    const root = document.documentElement;
    const probe = document.createElement("span");
    probe.style.cssText = "position:fixed;visibility:hidden;pointer-events:none;background-color:var(--dsw-specific-sidebar-fill);color:var(--dsw-alias-label-primary)";
    document.body.append(probe);
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 1;
    const context = canvas.getContext("2d", {willReadFrequently: true});
    if (context === null) throw new Error("Desktop caption requires a 2D canvas context");
    const nativeColor = color => {
      context.clearRect(0, 0, 1, 1);
      context.fillStyle = color;
      context.fillRect(0, 0, 1, 1);
      const [red, green, blue, alpha] = context.getImageData(0, 0, 1, 1).data;
      return `rgba(${red}, ${green}, ${blue}, ${Number(alpha) / 255})`;
    };
    let previous = "";
    let sending = Promise.resolve();
    const send = () => {
      const style = getComputedStyle(probe);
      const color = nativeColor(style.backgroundColor);
      const symbolColor = nativeColor(style.color);
      const current = JSON.stringify([root.lang, color, symbolColor]);
      if (current === previous) return;
      previous = current;
      const owner = {token, documentId: window.__DSH_BOOT_DOCUMENT_ID__ ?? ""};
      sending = sending.then(() => invoke("shell_windows_appearance", {...owner, color, symbolColor})).catch(console.error);
    };
    const observer = new MutationObserver(send);
    observer.observe(root, {attributes: true, attributeFilter: ["lang"]});
    observer.observe(document.body, {attributes: true, attributeFilter: ["data-ds-dark-theme", "style"]});
    observer.observe(document.head, {childList: true, subtree: true, characterData: true});
    document.head.addEventListener("load", send, true);
    window.addEventListener("pagehide", () => {
      observer.disconnect();
      probe.remove();
      document.head.removeEventListener("load", send, true);
    }, {once: true});
    send();
  };
  if (document.readyState === "loading") window.addEventListener("DOMContentLoaded", install, {once: true});
  else install();
})
