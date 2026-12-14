import { flushSync, mount, unmount } from 'svelte';

export function mountComponent(Component, target, initial, context) {
  let props = $state({ ...initial });
  let instance;
  flushSync(() => { instance = mount(Component, { target, props, context }); });
  return {
    instance,
    update(values) { flushSync(() => Object.assign(props, values)); },
    destroy() { return unmount(instance); }
  };
}
