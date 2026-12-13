import { invoke } from '@tauri-apps/api/core';
import {cancel,release} from './shell/electron-cleanup.js';

const encoder = new TextEncoder();
const units = text => Array.from({ length: text.length }, (_, i) => text.charCodeAt(i));

export const desktopFileDrag = Object.freeze({
  async prepare(source, requestId) {
    if (typeof requestId !== 'string') throw Error('Invalid file preparation identity');
    const { bytes, ...metadata } = source;
    if (metadata.kind === 'bytes' && !(bytes instanceof Uint8Array)) throw Error('Invalid file drag request');
    // Node encodes native filenames using replacement characters for isolated UTF-16 surrogates.
    for (const key of ['name', 'mediaType', 'outputExtension']) {
      if (typeof metadata[key] === 'string') metadata[key] = metadata[key].toWellFormed();
    }
    if (metadata.kind === 'resource') {
      if (typeof metadata.address !== 'string') throw Error('Invalid file drag request');
      metadata.address = units(metadata.address);
    }
    const header = encoder.encode(JSON.stringify({ source: metadata, requestId: units(requestId) }));
    const length = metadata.kind === 'bytes' ? bytes.byteLength : 0;
    const body = new Uint8Array(4 + header.length + length);
    new DataView(body.buffer).setUint32(0, header.length, true);
    body.set(header, 4);
    if (length) body.set(bytes, 4 + header.length);
    return (await invoke('file_drag_prepare', body)) ?? undefined;
  },
  cancel,
  start(handle) {
    return typeof handle === 'string' ? invoke('file_drag_start', { handle }) : Promise.resolve(false);
  },
  release,
});
