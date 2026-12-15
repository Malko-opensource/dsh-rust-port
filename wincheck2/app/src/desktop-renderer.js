import {SlotRegistry} from './client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installRenderer} from './renderer-lifecycle.js';
import {RendererModules} from './renderer-modules.js';
import {mountTheme} from './theme-styles.ts';
import RootOutlet from './RootOutlet.svelte';
export {SlotRegistry};
export const inject = ['modules'];
export function apply(ctx) {
  new SlotRegistry(ctx);
  const styles = new RendererModules(ctx.modules);
  ctx.effect(() => mountTheme(styles), 'ui-renderer: packaged theme');
  installRenderer(ctx, {
    renderRoot(registry, owner) { return {component:RootOutlet, props:{registry,owner}}; }
  }, styles);
}
