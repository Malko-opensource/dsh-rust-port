import { remoteFailure } from './remote-failure.js';
import { invoke } from '@tauri-apps/api/core';
import { HistoricalImageCache } from './ported/packages/client/ui-conversation/src/client/conversation/historical-images.js';

// A passive transcript owns one window-bound history lease. Give the original
// cache that binding's cleanup hook and its binary attachment transport.
export function historicalImages(sessionId, lease) {
  const disposers = new Set();
  function effect(start) {
    const cleanup = start();
    function dispose() {
      if (disposers.delete(dispose)) cleanup();
    }
    disposers.add(dispose);
    return dispose;
  }
  const binding = { ctx: { effect }, session: {
    async readAttachment(attachment) {
      const { attachmentId, mediaType, bytes, width, height } = attachment;
      try {
        const raw = await invoke('read_session_image', {
          lease: lease(), attachment: { attachmentId, mediaType, bytes, width, height }
        });
        return { ok: true, value: { attachment, data: new Uint8Array(raw) } };
      } catch (reason) {
        const failure = remoteFailure(reason);
        if (failure) return { ok: false, error: failure };
        throw reason;
      }
    }
  }};
  const cache = new HistoricalImageCache({ effect }, { binding: id => id === sessionId ? binding : undefined });
  const load = attachment => cache.resolve(sessionId, attachment);
  load.peek = attachment => cache.peek(sessionId, attachment);
  return { load, dispose() { for (const stop of [...disposers]) stop(); } };
}
