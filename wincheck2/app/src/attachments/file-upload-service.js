// Browser upload service. The packaged Host receives backpressured binary IPC.
import {invoke} from '@tauri-apps/api/core';
import {bytesToBase64} from '../ported/packages/util/crypto/src/browser-base64.js';
import {RemoteError} from '../ported/packages/typert/protocol/src/remote-error.js';
import {remoteFailure} from '../remote-failure.js';

export const inject = ['remote'];
const chunkBytes = 256 * 1024;
const route = 'api/session/uploadFileBinary';

function businessResult(raw) {
  const result = JSON.parse(raw);
  if (result?.ok === true) return result;
  if (result?.ok === false && typeof result.error?.code === 'string' &&
      typeof result.error.message === 'string' && result.error.details != null) {
    return {ok:false, error:new RemoteError(result.error.code, result.error.message, result.error.details)};
  }
  throw new TypeError('file upload transport returned an invalid result');
}

async function nativeUpload(request, body, signal, onProgress) {
  signal?.throwIfAborted();
  const blob = body instanceof Blob;
  const reader = (blob ? body.stream() : body).getReader();
  let uploadId;
  const cancel = () => {
    void reader.cancel(signal?.reason).catch(() => {});
    if (uploadId !== undefined) {
      void invoke('file_upload_end', {uploadId, cancel:true}).catch(() => {});
    }
  };
  signal?.addEventListener('abort', cancel, {once:true});
  let done = false;
  let loaded = 0;
  try {
    uploadId = await invoke('file_upload_begin', {request: JSON.stringify(request)});
    signal?.throwIfAborted();
    read: for (;;) {
      const item = await reader.read();
      signal?.throwIfAborted();
      if (item.done) break;
      if (!(item.value instanceof Uint8Array)) throw new TypeError('File stream returned a non-byte chunk');
      for (let index = 0; index < item.value.length; index += chunkBytes) {
        const bytes = item.value.slice(index, index + chunkBytes);
        const accepted = await invoke('file_upload_chunk', bytes, {headers:{'x-dsh-upload-id':uploadId}});
        signal?.throwIfAborted();
        if (!accepted) break read;
        loaded += bytes.byteLength;
        onProgress?.({loaded, ...(blob ? {total:body.size} : {})});
      }
    }
    const response = await invoke('file_upload_end', {uploadId, cancel:false});
    done = true;
    signal?.throwIfAborted();
    return businessResult(response);
  } finally {
    if (!done) cancel();
    void reader.cancel().catch(() => {});
    reader.releaseLock();
    signal?.removeEventListener('abort', cancel);
  }
}

async function webUpload(request, body, signal, onProgress) {
  const query = new URLSearchParams({sessionId:request.sessionId});
  if (request.name !== undefined) query.set('name', request.name);
  if (request.mediaType !== undefined) query.set('mediaType', request.mediaType);
  const path = route + '?' + query.toString();
  const custom = globalThis.__DSH_FILE_UPLOAD__?.fetch;
  if (body instanceof Blob && onProgress && custom === undefined) {
    signal?.throwIfAborted();
    const xhr = new XMLHttpRequest();
    const text = await new Promise((resolve, reject) => {
      const abort = () => xhr.abort();
      xhr.open('POST', path);
      xhr.withCredentials = true;
      xhr.setRequestHeader('content-type', 'application/octet-stream');
      xhr.upload.onprogress = event => onProgress({
        loaded:event.loaded, ...(event.lengthComputable ? {total:event.total} : {}),
      });
      const settle = () => signal?.removeEventListener('abort', abort);
      xhr.onload = () => {
        settle();
        if (xhr.status === 200) resolve(xhr.responseText);
        else reject(new Error('file upload transport failed with HTTP ' + xhr.status));
      };
      xhr.onerror = () => { settle(); reject(new Error('background upload transport failed')); };
      xhr.onabort = () => { settle(); reject(signal?.reason ?? new DOMException('Aborted', 'AbortError')); };
      signal?.addEventListener('abort', abort, {once:true});
      xhr.send(body);
    });
    return businessResult(text);
  }
  let reader;
  if (onProgress && body instanceof ReadableStream && custom === undefined) {
    reader = body.getReader();
    let loaded = 0;
    body = new ReadableStream({
      async pull(controller) {
        const item = await reader.read();
        if (item.done) {
          controller.close();
          return;
        }
        if (!(item.value instanceof Uint8Array)) throw new TypeError('File stream returned a non-byte chunk');
        loaded += item.value.byteLength;
        onProgress({loaded});
        controller.enqueue(item.value);
      },
      cancel(reason) { return reader.cancel(reason); },
    });
  }
  try {
    const response = await (custom ?? fetch)(path, {
      method:'POST', headers:{'content-type':'application/octet-stream'}, body, signal,
      ...(body instanceof ReadableStream ? {duplex:'half'} : {}),
    });
    if (response.status !== 200) throw new Error('file upload transport failed with HTTP ' + response.status);
    return businessResult(await response.text());
  } finally {
    if (reader) {
      void reader.cancel().catch(() => {});
      reader.releaseLock();
    }
  }
}

function install(ctx, transport) {
  const lifetime = new AbortController();
  const withLifetime = signal => signal === undefined
    ? lifetime.signal : AbortSignal.any([signal, lifetime.signal]);
  async function raw(request, body, signal, onProgress) {
    signal = withLifetime(signal);
    try {
      return await transport(request, body, signal, onProgress);
    } catch (error) {
      signal?.throwIfAborted();
      const failure = remoteFailure(error);
      if (failure) return {ok:false, error:failure};
      throw error;
    }
  }
  const dispose = ctx.reflect.provide('fileUpload', {
    upload(sessionId, data, name, signal, onProgress) {
      if (data instanceof Uint8Array) {
        return ctx.remote.fileUploads.upload(sessionId, {
          data:bytesToBase64(data), ...(name === undefined ? {} : {name}),
        },withLifetime(signal));
      }
      return raw({sessionId,name}, data, signal, onProgress);
    },
    uploadImage(sessionId, data, mediaType, name, signal, onProgress) {
      return raw({sessionId,name,mediaType}, data, signal, onProgress);
    },
  });
  ctx.effect(() => () => { lifetime.abort(); void dispose(); }, 'file-upload: service');
}

export function apply(ctx) { install(ctx, webUpload); }
export function applyPackaged(ctx) { install(ctx, nativeUpload); }
