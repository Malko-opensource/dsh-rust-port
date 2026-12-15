import {invoke} from '@tauri-apps/api/core';

// Original preload-app.ts `fileActions`. Page-owned blob: and data: bytes are
// streamed here in bounded chunks; http(s) originals are fetched by the shell
// without page cookies. Every call names its document so the shell can refuse
// a successor document and cancel when this one navigates or closes.
const CHUNK = 1024 * 1024;
const documentId = () => window.__DSH_BOOT_DOCUMENT_ID__ ?? '';

async function streamPage(request) {
  const owner = documentId();
  const url = new URL(request.url);
  const response = await fetch(url.href);
  if (!response.ok || response.body === null) throw new Error('File download interrupted');
  const reader = response.body.getReader();
  // A data: URL's payload streams as chunks like a blob's, never inside this request.
  const source = url.protocol === 'data:' ? {...request, url: 'data:,'} : request;
  let opened;
  try {
    opened = await invoke('shell_file_save', {documentId: owner, request: source,
      sourceType: response.headers.get('content-type') ?? undefined});
  } catch (error) {
    await reader.cancel().catch(() => {});
    throw error;
  }
  if (opened.transfer === undefined) {
    await reader.cancel().catch(() => {});
    return opened;
  }
  const headers = {'x-dsh-file-save-transfer': String(opened.transfer), 'x-dsh-document': owner};
  try {
    for (;;) {
      const {done, value} = await reader.read();
      if (done) break;
      for (let offset = 0; offset < value.byteLength; offset += CHUNK) {
        await invoke('shell_file_save', value.subarray(offset, offset + CHUNK), {headers});
      }
    }
  } catch (error) {
    await reader.cancel().catch(() => {});
    await invoke('shell_file_save', {documentId: owner, transfer: opened.transfer, complete: false}).catch(() => {});
    throw error;
  }
  return invoke('shell_file_save', {documentId: owner, transfer: opened.transfer, complete: true});
}

async function save(request) {
  const url = new URL(request.url);
  if (url.protocol === 'blob:' || url.protocol === 'data:') return streamPage(request);
  return invoke('shell_file_save', {documentId: documentId(), request});
}

async function readClipboardImage(url) {
  const body = new Uint8Array(await invoke('shell_clipboard_image_read', {documentId: documentId(), url}));
  const length = new DataView(body.buffer, body.byteOffset, body.byteLength).getUint32(0, true);
  return {
    mediaType: new TextDecoder().decode(body.subarray(4, 4 + length)),
    bytes: body.slice(4 + length),
  };
}

/** @type {import('./ported/packages/client/ui-file-actions/src/types.ts').DesktopFileActions} */
export const desktopFileActions = Object.freeze({save, readClipboardImage});
