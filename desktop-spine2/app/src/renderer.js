import {UiRenderer as RendererLifecycle} from './renderer-lifecycle.js';
import {RendererModules} from './renderer-modules.js';

export {installRenderer} from './renderer-lifecycle.js';

// Standalone mounts can still supply a modules service and an explicit component.
export class UiRenderer extends RendererLifecycle {
  constructor(context = new RendererModules()) {
    super(context.slots ? context : {modules:context, slots:{provideRoot: () => () => {}}});
  }

  mount(container, component, props = {}) {
    return super.mount(container, component && (() => ({component, props})));
  }
}
