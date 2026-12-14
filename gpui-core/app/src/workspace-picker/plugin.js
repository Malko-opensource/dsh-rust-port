// Port of the `workspace.picker` part of packages/client/ui-workspace/src/client/index.ts: the root `workspaces`
// hook (index.ts:167-170), the Factory's directory-flow occupancy source (index.ts:191-199) and the picker inject
// (index.ts:374-377), and the Factory registration itself (index.ts:433-441), with the same name, scope, child hole,
// inject and locale namespace. The rest of ui-workspace (browser, hero picker, session actions) is not ported here.
//
// Differences from the original apply, all deliberate:
// - The `workspace` dictionaries (index.ts:178) are not registered here: the desktop shell already registers that
//   namespace (desktop-services.js:16) and the product locale refuses a second registration of the same locales.
// - The root keyed hook `workspaceAccess` (index.ts:171-175) is not provided: the picker does not read it and the
//   product has no `remoteAccess.source` yet.
// - The product has no client `workspace.picker.directoryFlow` occupant unless the native directory-picker plugin
//   (shell-views/directory-plugin.js, needs `uiWorkspace` + `remoteAccess` and the two other ui-workspace holes) is
//   active; without one the Factory offers no "Add workspace…" entry, exactly as the original does with an empty hole.
import WorkspacePickerFactory from './WorkspacePickerFactory.svelte';

export const name = '@deepseek-ai/dsh-client-ui-workspace';
/** Services this half reads: the slot registry, the Client Workspace service, and the locale face the seat needs. */
export const inject = ['slots', 'workspaces', 'locale'];

/** Dictionary namespace owned by ui-workspace. */
const NS = 'workspace';

/**
 * Register the `workspace.picker` Factory and the root data it reads.
 * @param ctx - client root context.
 */
export function apply(ctx) {
  const workspaces = ctx.workspaces;
  ctx.slots.provideRoot({ hooks: { workspaces: workspaces.list } });
  // Stable per-surface occupancy source: true while the surface's directory-flow hole is filled.
  const flowSource = hole => ({
    getSnapshot: () => ctx.slots.entries(hole).length > 0,
    subscribe: listener => ctx.slots.subscribe(hole, listener),
  });
  const factoryFlowSource = flowSource('workspace.picker.directoryFlow');
  const pickerInjected = directoryFlow => () => ({
    createWorkspace: input => workspaces.create(input),
    hooks: { directoryFlow },
  });
  // The reusable picker depends on no other declaration, so the definition and its directory-flow hole live for
  // this plugin's lifetime.
  ctx.slots.registerFactory({
    name: 'workspace.picker',
    scope: 'root',
    children: { 'workspace.picker.directoryFlow': { kind: 'single', scope: 'root' } },
    inject: pickerInjected(factoryFlowSource),
    locale: NS,
  }, WorkspacePickerFactory);
}
