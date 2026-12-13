// Mount a Svelte component as an island inside a React tree (the editor replay's stand-ins for the original's React
// editor views): reactive props, synchronous effects (Lexical's root binding lands during React's layout phase).
import {flushSync, mount, unmount} from 'svelte';

export function mountIsland(component, target, initial) {
  const props = $state({...initial});
  const instance = mount(component, {target, props});
  flushSync();
  return {
    props,
    update(next) {
      for (const [key, value] of Object.entries(next)) if (props[key] !== value) props[key] = value;
      flushSync();
    },
    destroy() { void unmount(instance); },
  };
}
