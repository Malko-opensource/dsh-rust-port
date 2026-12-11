import {invoke} from '@tauri-apps/api/core';

// Original preload-app.ts `fileActions`. Page-owned blob: and data: bytes are
// read here; http(s) originals are fetched by the shell without page cookies.
async function save(request) {
  const url = new URL(request.url);
  if (url.protocol !== 'blob:' && url.protocol !== 'data:') return invoke('shell_file_save', {request});
  const response = await fetch(url.href);
  if (!response.ok) throw new Error('File download interrupted');
  const bytes = new Uint8Array(await response.arrayBuffer());
  return invoke('shell_file_save', bytes, {headers: {'x-dsh-file-save': encodeURIComponent(JSON.stringify(request))}});
}

async function readClipboardImage(url) {
  const body = new Uint8Array(await invoke('shell_clipboard_image_read', {url}));
  const length = new DataView(body.buffer, body.byteOffset, body.byteLength).getUint32(0, true);
  return {
    mediaType: new TextDecoder().decode(body.subarray(4, 4 + length)),
    bytes: body.slice(4 + length),
  };
}

/** @type {import('./ported/packages/client/ui-file-actions/src/types.ts').DesktopFileActions} */
export const desktopFileActions = Object.freeze({save, readClipboardImage});
