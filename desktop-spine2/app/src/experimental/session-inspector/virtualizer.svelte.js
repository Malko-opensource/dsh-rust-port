// Svelte state factory equivalent of @tanstack/react-virtual's useVirtualizer over the framework-agnostic
// @tanstack/virtual-core (same version as the original's). As in React: options are applied on every evaluation,
// _didMount runs once after mount and _willUpdate after every evaluation; onChange schedules a re-evaluation.
import { untrack } from 'svelte';
import { elementScroll, observeElementOffset, observeElementRect, Virtualizer } from '@tanstack/virtual-core';

/**
 * @param options - Getter returning the current virtualizer options (read on every evaluation).
 * @param read - Reads the evaluation result from the instance after options are applied.
 * @returns `{ instance, current }`; `current` is the latest `read(instance)` result.
 */
export function createVirtualizer(options, read) {
  let version = $state(0);
  let evaluating = false;
  const resolved = () => ({
    observeElementRect, observeElementOffset, scrollToFn: elementScroll, ...options(),
    onChange: () => {
      // A change reported while options are being applied is picked up by the next evaluation.
      if (evaluating) queueMicrotask(() => { version++; });
      else version++;
    },
  });
  const instance = new Virtualizer(untrack(resolved));
  const current = $derived.by(() => {
    void version;
    evaluating = true;
    try {
      instance.setOptions(resolved());
      return read(instance);
    } finally {
      evaluating = false;
    }
  });
  $effect(() => untrack(() => instance._didMount()));
  $effect(() => {
    void current;
    return untrack(() => instance._willUpdate());
  });
  return { instance, get current() { return current; } };
}
