// Identity-preserving variant of tools/ui-test/mount.svelte.js for the session-inspector parity tests: every prop
// is a per-key $state.raw box (created on first read, so props added by a later update are reactive too), so
// inspected values keep their identity (WeakMap references, cycle detection) instead of becoming deep $state proxies.
import { flushSync, mount, unmount } from 'svelte';
// Note: a box first created while a reaction runs is not tracked by that reaction (Svelte ignores sources created
// inside the current reaction), so tests pass every prop the component reads in the initial props.

class Box { value = $state.raw(); present = $state(false); }

export function mountComponent(Component, target, initial, context) {
  const boxes = new Map();
  const box = key => { let found = boxes.get(key); if (!found) boxes.set(key, found = new Box()); return found; };
  const define = (key, value) => { const entry = box(key); entry.value = value; entry.present = true; };
  for (const [key, value] of Object.entries(initial)) define(key, value);
  const props = new Proxy({}, {
    get: (_, key) => typeof key === 'string' ? box(key).value : undefined,
    has: (_, key) => typeof key === 'string' && box(key).present,
    ownKeys: () => [...boxes].filter(([, entry]) => entry.present).map(([key]) => key),
    getOwnPropertyDescriptor: (_, key) => typeof key === 'string' && box(key).present
      ? { enumerable: true, configurable: true, value: box(key).value } : undefined,
  });
  let instance;
  flushSync(() => { instance = mount(Component, { target, props, context }); });
  return {
    instance,
    update(values) { flushSync(() => { for (const [key, value] of Object.entries(values)) define(key, value); }); },
    destroy() { return unmount(instance); }
  };
}
