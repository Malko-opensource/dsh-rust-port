// Port of useDescription in client-ui-forge/src/client/review-page/ReviewDetail.tsx: the description read for one change
// request, read again when it changes and before its signed images expire. Call during component initialization.
import { untrack } from 'svelte';

/** How long before signed image addresses expire the description is read again, in milliseconds. */
const IMAGE_RENEWAL_MS = 30_000;

/**
 * @param {() => string} url
 * @param {() => string | null} updatedAt
 * @param {() => (url: string, signal: AbortSignal) => Promise<any>} read
 */
export function createDescription(url, updatedAt, read) {
  let attempt = $state(0);
  let state = $state.raw(null);
  const key = $derived(`${url()}\n${updatedAt() ?? ''}\n${attempt}`);
  $effect(() => {
    const shown = url(), keyed = key, reader = read();
    const controller = new AbortController();
    void reader(shown, controller.signal).then((result) => {
      if (controller.signal.aborted) return;
      const previous = untrack(() => state);
      state = result.ok
        ? { key: keyed, description: result.value, failure: null }
        : { key: keyed, description: previous?.key.startsWith(`${shown}\n`) === true ? previous.description : null, failure: result.error.message };
    });
    return () => { controller.abort(); };
  });
  const expireAt = $derived(state?.description?.imagesExpireAt ?? null);
  $effect(() => {
    const expiry = expireAt;
    if (expiry === null) return;
    const delay = Math.max(0, Date.parse(expiry) - Date.now() - IMAGE_RENEWAL_MS);
    if (!Number.isFinite(delay)) return;
    const timer = setTimeout(() => { attempt += 1; }, delay);
    return () => { clearTimeout(timer); };
  });
  const current = $derived(state !== null && state.key.startsWith(`${url()}\n`) ? state : null);
  return {
    get description() { return current?.description ?? null; },
    get failure() { return current?.failure ?? null; },
    retry() { attempt += 1; },
  };
}
