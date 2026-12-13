// Port of client-ui-forge/src/client/review-page/host-stream.ts (`useHostStream`): read one Host stream while its key
// is not null, keeping its latest frame. A new key or a retry closes the open stream and opens another; destroying the
// owning component closes it. Call during component initialization; arguments are getters, read reactively.
import { untrack } from 'svelte';
import { rendered } from '../../shared/rendered.svelte.js';
import { remoteErrorOf } from '../../../gateway/protocol/index.js';

const ENDED = { code: 'ended', message: '' };

/**
 * @param {() => (key: string, signal: AbortSignal) => AsyncIterable<any> & { dispose(): void }} open - opens the stream for a key.
 * @param {() => string | null} key - identity of the stream to read, or null to read none.
 * @param {() => (listener: () => void) => () => void} subscribeReset - subscribes to transport resets, after which the stream opens again.
 * @returns {{ readonly current: { frame: any, stopped: { code: string, message: string } | null, retry(): void } }} as the
 *   last flush shows it (rendered.svelte.js).
 */
export function createHostStream(open, key, subscribeReset) {
  let attempt = $state(0);
  let read = $state.raw(null);
  // Resets the subscriber delivered while the listener was being registered, not yet counted as an attempt.
  let held = $state(0);
  let registering = false;
  // The one function the subscriber is given and the result offers, as the original's `retry`. A reset delivered while
  // registering is held: the original's effects of one commit all see the attempt of that render, so the stream opens
  // first and the reset reopens it.
  const retry = () => { if (registering) held += 1; else attempt += 1; };
  // What each of the original's two effects last set up: its dependencies and its cleanup.
  const subscription = { subscribe: undefined, cleanup: undefined };
  const reading = { ran: false, key: undefined, opener: undefined, attempt: undefined, cleanup: undefined };
  const openStream = (shown, opener) => {
    if (shown === null) return undefined;
    const controller = new AbortController();
    const stream = opener(shown, controller.signal);
    const show = (stopped) => {
      const previous = untrack(() => read);
      read = { key: shown, frame: previous?.key === shown ? previous.frame : undefined, stopped };
    };
    show(null);
    void (async () => {
      try {
        for await (const frame of stream) {
          if (controller.signal.aborted) return;
          read = { key: shown, frame, stopped: null };
        }
        if (controller.signal.aborted) return;
        show(ENDED);
      } catch (error) {
        if (controller.signal.aborted) return;
        const failure = remoteErrorOf(error);
        show({ code: failure?.code ?? 'ended', message: failure?.message ?? (error instanceof Error ? error.message : String(error)) });
      }
    })();
    return () => {
      controller.abort();
      stream.dispose();
    };
  };
  // What the cleanup phase left for the setup phase to start: the subscriber to register, the stream to open.
  const pending = { subscribe: undefined, stream: undefined };
  // The original's subscription and stream effects, split as React commits them: every changed effect's cleanup runs
  // before any setup, also across instances and components (a reset shared by two reads closes both streams, then opens
  // both). The cleanups run in a pre-effect, ahead of every user effect of the flush; the setups in the user effect below.
  // Each part reruns only for its own dependencies.
  $effect.pre(() => {
    const subscribe = subscribeReset(), shown = key(), opener = open(), tried = attempt;
    untrack(() => {
      const resubscribe = subscription.subscribe !== subscribe;
      const reopen = !reading.ran || reading.key !== shown || reading.opener !== opener || reading.attempt !== tried;
      if (resubscribe) { subscription.cleanup?.(); subscription.cleanup = undefined; subscription.subscribe = subscribe; pending.subscribe = subscribe; }
      if (reopen) {
        reading.cleanup?.(); reading.cleanup = undefined;
        Object.assign(reading, { ran: true, key: shown, opener, attempt: tried });
        pending.stream = { shown, opener };
      }
    });
  });
  $effect(() => {
    void subscribeReset(); void key(); void open(); void attempt;
    untrack(() => {
      const { subscribe, stream } = pending;
      pending.subscribe = undefined; pending.stream = undefined;
      if (subscribe !== undefined) {
        registering = true;
        try { subscription.cleanup = subscribe(retry); }
        finally { registering = false; }
      }
      if (stream !== undefined) reading.cleanup = openStream(stream.shown, stream.opener);
    });
  });
  // On destroy, in the original's effect order: unsubscribe, then close the stream.
  $effect(() => () => {
    subscription.cleanup?.();
    reading.cleanup?.();
  });
  $effect(() => {
    if (held === 0) return;
    untrack(() => { held = 0; attempt += 1; });
  });
  // A result per change, as the original returns one per render.
  return rendered(() => {
    const current = read !== null && read.key === key() ? read : null;
    return { frame: current?.frame, stopped: current?.stopped ?? null, retry };
  });
}
