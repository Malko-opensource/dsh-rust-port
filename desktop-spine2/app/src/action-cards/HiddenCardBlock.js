// Port of HiddenCardBlock (packages/client/ui-action-cards/src/client/Card.tsx @ 841f76d).
/**
 * Hide an `action-card` block wherever the Chat flow renders Markdown: its card appears below the turn's final answer.
 * A Svelte 5 component is a function of (anchor, props); this one adds nothing at its anchor, so the block's JSON is
 * never shown. Called without an anchor, as the original's function component is, it returns null.
 * @returns {null} nothing.
 */
export function HiddenCardBlock() {
  return null;
}
