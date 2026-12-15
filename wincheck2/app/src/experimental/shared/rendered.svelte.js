// The result of a hook as a render shows it, for rune modules ported from React hooks: a React hook returns a fresh
// result each render, which a caller may keep, and every call within one batch of updates acts on the result of the
// last render. `rendered(compute)` recomputes the result when its inputs change; a read from an effect or the template
// (a tracking read: the render) sees the new result, and a read outside them (an event handler, a timer, `untrack`)
// sees the result last published, so a result read or kept between two flushes stays as it was. The result is published
// by the first tracking read of a flush, whichever reader comes first, or else by the helper's own pre-effect.
//
// Safe use, and the one limit: Svelte offers no way to tell an untracked read inside a flush (`untrack` in a reaction)
// from one in an event handler, so an untracked read in a flush returns the new result only once it is published, that
// is, after a tracking read of it or the helper's pre-effect has run in that flush; earlier, it returns the previous
// result. In a flush, Svelte runs every pre-effect (and template update) while it walks the tree and the passive
// `$effect`s after that walk, so the limit concerns only untracked reads in a pre-effect, template expression or derived
// that runs before the helper's pre-effect. Untracked reads in a passive `$effect`, or in the cleanup it runs before it
// reruns, come after the publication and are safe. So are reads in event handlers, timers and async continuations,
// which run outside flushes. The ported modules read it untracked only in those places, in particular:
// - client-ui-forge/highlight-context.svelte.js `finish()` reads `shown.current` untracked, synchronously from its
//   passive effect when no run needs computing (`next(0)`), else from an idle callback: after the publication.
// - client-ui-office-frame-forwarding/View.svelte's touch-selection `release` (touch-selection.ts calls it from the
//   binding's cleanup) reads `interaction.current.cancelPointer` in a passive effect's cleanup: on a rerun after the
//   publication; when the view is destroyed, `mounted` is already false (its effect is cleaned up first), so it reads
//   nothing.
// client-ui-forge-hooks.test.js "rendered" asserts both sides of the limit.
import { untrack } from 'svelte';

/**
 * Call during component initialization.
 * @param {() => any} compute - builds the result from reactive inputs; a new object for each change.
 * @returns {{readonly current: any}} the result as the render shows it.
 */
export function rendered(compute) {
  const next = $derived.by(compute);
  let shown = untrack(() => next);
  $effect.pre(() => { shown = next; });
  return {
    get current() {
      if (!$effect.tracking()) return shown;
      shown = next;
      return shown;
    },
  };
}
