// Per-document id that native commands re-read from the live top document
// (document_owner.rs). Windows defines it earlier in renderer_boot.js.
if (!Object.prototype.hasOwnProperty.call(window, "__DSH_BOOT_DOCUMENT_ID__")) {
  Object.defineProperty(window, "__DSH_BOOT_DOCUMENT_ID__", {
    value: Array.from(crypto.getRandomValues(new Uint8Array(16)), x => x.toString(16).padStart(2, "0")).join(""),
  });
}
