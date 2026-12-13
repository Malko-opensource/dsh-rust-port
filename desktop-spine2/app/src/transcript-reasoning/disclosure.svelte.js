// The Chat node `useDisclosure` hook (packages/client/ui-chat/src/client/chat/use-disclosure.ts): each call owns one
// initially collapsed disclosure ({expanded, setExpanded, toggle}) under a reset generation; a disclosure opened under
// an older generation reads collapsed once the generation advances. `bindDisclosure(reset)` binds the hook to a
// seat's reset source ({getSnapshot, subscribe}, a number), subscribing only while a component reads it.
import {createSubscriber} from 'svelte/reactivity';

/**
 * One disclosure under a reset generation.
 * @param version - the generation (a number, or a function reading the current one).
 * @returns {expanded, setExpanded, toggle}.
 */
export function useDisclosure(version = 0) {
  const current = typeof version === 'function' ? version : () => version;
  let expandedVersion = $state(null);
  return {
    get expanded() { return expandedVersion === current(); },
    setExpanded(open) { expandedVersion = open ? current() : null; },
    toggle() { expandedVersion = expandedVersion === current() ? null : current(); },
  };
}

/**
 * Bind the hook to a reset source.
 * @param reset - {getSnapshot, subscribe}: the generation, advancing when the seat's Turn hides it.
 * @returns a hook with independent open state per call.
 */
export function bindDisclosure(reset) {
  const subscribe = createSubscriber(update => reset.subscribe(update));
  const version = () => { subscribe(); return reset.getSnapshot(); };
  return function useBoundDisclosure() {
    return useDisclosure(version);
  };
}
