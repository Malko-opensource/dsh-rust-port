// Port of `useReviewConversation` in client-ui-forge/src/client/review-page/ReviewChat.tsx: keep the conversation of the
// shown change request, retained while the page shows the change request so its draft takes quotes from any tab, and
// quote the change request in its draft once. Call during component initialization; arguments are getters.
import { untrack } from 'svelte';

/**
 * @param {() => any} frame - the shown change request, or undefined before its first frame.
 * @param {() => string | undefined} sessionId - the conversation recorded for the change request, or undefined before one.
 * @param {() => (sessionId: string | null) => void} onConversation - records the conversation, or forgets it for null.
 * @param {() => any} chat - what the chat asks of the forge panel (ReviewChatFace).
 * @returns {{ readonly failed: boolean, readonly reference: any, moveTo(id: string, adopt: (id: string) => void): void,
 *   markFilled(id: string): void, start(): Promise<any> }}
 */
export function createReviewConversation(frameOf, sessionIdOf, onConversationOf, chatOf) {
  // Each argument by its identity, as the original's effect dependencies compare them.
  const shownFrame = $derived(frameOf());
  const shownId = $derived(sessionIdOf());
  const recorder = $derived(onConversationOf());
  const shownChat = $derived(chatOf());
  const frame = () => shownFrame, sessionId = () => shownId, chat = () => shownChat;
  // The frame and recorder of the owner's last update, kept after it is destroyed, as the original's `latest` ref: a
  // connection that settles after the page moved on is recorded for the change request that started it.
  const latest = { frame: untrack(frameOf), onConversation: untrack(onConversationOf) };
  $effect.pre(() => {
    latest.frame = shownFrame;
    latest.onConversation = recorder;
  });
  let failed = $state(false);
  let reference = $state.raw(null);
  /** The conversation the page retains; releasing its reference ends the page's hold. */
  let held = null;
  const filled = new Map();
  let connecting = null;
  // A conversation that connects after the page stopped showing the change request is recorded but not retained.
  let alive = true;
  // Each action acts through the face of the update it was handed out in, as the original's callbacks close over it.
  const holdWith = (face, id) => {
    if (held?.sessionId === id) return;
    held?.reference.release();
    const retained = face.retain(id);
    held = { sessionId: id, reference: retained };
    reference = { sessionId: id, reference: retained };
  };
  const fillOnce = async (face, retained, shown) => {
    let filling = filled.get(retained.sessionId);
    if (filling === undefined) {
      filling = face.fill(retained, { kind: 'reference', frame: shown });
      filled.set(retained.sessionId, filling);
    }
    await filling;
  };
  $effect(() => {
    alive = true;
    return () => {
      alive = false;
      held?.reference.release();
      held = null;
    };
  });
  const url = $derived(frame()?.url);
  $effect(() => {
    const id = sessionId(), shownUrl = url, face = chat();
    if (id === undefined || shownUrl === undefined) return;
    untrack(() => {
      holdWith(face, id);
      face.stage(id, shownUrl);
    });
  });
  $effect(() => {
    const shown = frame(), held = reference, id = sessionId(), face = chat();
    if (shown === undefined || held === null || held.sessionId !== id) return;
    untrack(() => { void fillOnce(face, held.reference, shown); });
  });
  // `moveTo` and `start` are new for each face, and `start` for each recorded conversation, as the original's callbacks;
  // each acts through the face it was made with.
  const moveTo = $derived.by(() => {
    const face = shownChat;
    return (id, adopt) => {
      const previous = held;
      const retained = face.retain(id);
      try {
        adopt(id);
      } catch (error) {
        retained.release();
        throw error;
      }
      held = { sessionId: id, reference: retained };
      reference = { sessionId: id, reference: retained };
      previous?.reference.release();
    };
  });
  const start = $derived.by(() => {
    const face = shownChat, recorded = shownId;
    return async () => {
      const shown = latest.frame;
      if (shown === undefined) return undefined;
      let id = recorded;
      if (id === undefined) {
        // Quotes that start the conversation together share one connection, retention, binding, and record.
        connecting ??= face.connect(shown).catch(() => undefined).then((connected) => {
          connecting = null;
          if (connected === undefined) {
            if (alive) failed = true;
            return undefined;
          }
          face.stage(connected, shown.url);
          latest.onConversation(connected);
          if (alive) holdWith(face, connected);
          return connected;
        });
        id = await connecting;
        if (id === undefined || !alive) return undefined;
      }
      holdWith(face, id);
      const retained = held?.reference;
      if (retained === undefined) return undefined;
      await fillOnce(face, retained, shown);
      return retained;
    };
  });
  return {
    get failed() { return failed; },
    get reference() {
      const id = sessionId();
      return reference !== null && reference.sessionId === id ? reference.reference : null;
    },
    get moveTo() { return moveTo; },
    markFilled(id) { filled.set(id, Promise.resolve()); },
    get start() { return start; },
  };
}
