// Port of packages/experimental/cua/src/client/index.ts + mount.ts: the optional Computer Use permission Remote and
// its browser controls through the existing composer, plugin-page and overlay slots. Same services, slot names,
// keys, ids, priority and effect label as the original mountCuaPermissions.
import cuaRemote from '../../gateway/remotes/owners/dsh-cua.js';
import { PermissionController } from '../../client-modules/packages/experimental/cua/src/client/controller.js';
import { de, en, es, fr, ja, NS, pt, ru, zh } from '../../ported/packages/experimental/cua/src/client/locales.ts';
import { selectApplicationApproval } from '../../projected-ui/packages/experimental/cua/src/client/ApplicationApproval/values.js';
import ApplicationApproval from './ApplicationApproval.svelte';
import PermissionPanel from './PermissionPanel.svelte';
import PermissionSetup from './PermissionSetup.svelte';
import PermissionToast from './PermissionToast.svelte';

export const name = '@deepseek-ai/dsh-cua';
/** Existing browser registries needed by the optional permission UI. */
export const inject = ['remote', 'slots', 'locale'];

const BUNDLE = '@deepseek-ai/dsh-cua-bundle';

/**
 * mount.ts mountCuaPermissions: mount the permission Remote, then register the UI once its services exist.
 * @param ctx Browser plugin context.
 * @param contribution Generated permission Remote definitions.
 * @returns Cleanup for the optional Remote and UI registrations.
 */
export async function mountCuaPermissions(ctx, contribution) {
  const transport = ctx.plugin(async (owner) => { await owner.remote.$mount(contribution); });
  const ui = ctx.inject(['remote.cuaAccess', 'remote.pluginInventory', 'slots', 'locale'], (ctx) => {
    ctx.effect(() => ctx.locale.register(NS, { en, zh, ja, es, fr, de, ru, pt }));
    const controller = new PermissionController(ctx.remote.cuaAccess, () => ctx.locale.getSnapshot().active, async () => {
      const result = await ctx.remote.pluginInventory.list();
      if (!result.ok) return result;
      return { ok: true, value: result.value.entries.some(entry => entry.enabled && entry.moduleName === '@deepseek-ai/dsh-cua-windows') };
    });
    const face = controller.face();
    ctx.slots.inject('conversation.composer', () => ctx.slots.register({
      name: 'conversation.composer', priority: -1, locale: NS,
      select: ({ pendingInteraction }) => selectApplicationApproval(pendingInteraction),
      inject: () => ({ resolveText: text => ctx.locale.resolveText(text) }),
    }, ApplicationApproval));
    // The product has no client `pluginChanges` service yet: this scope stays inactive until one is provided.
    ctx.inject(['pluginChanges'], (scope) => {
      const changes = scope.pluginChanges.bundle(BUNDLE);
      const synchronize = () => { controller.setChanging(changes.getSnapshot()); };
      synchronize();
      scope.effect(() => {
        const unsubscribe = changes.subscribe(synchronize);
        return () => { unsubscribe(); controller.setChanging(false); };
      });
    });
    ctx.effect(() => () => controller.dispose());
    ctx.on('connection/reset', face.refresh);
    ctx.slots.inject('plugins.bundle.config', () => ctx.slots.register({
      name: 'plugins.bundle.config', key: BUNDLE, locale: NS, inject: () => face,
    }, PermissionPanel));
    ctx.slots.inject('plugins.bundle.activation', () => ctx.slots.register({
      name: 'plugins.bundle.activation', key: BUNDLE, locale: NS, inject: () => face,
    }, PermissionSetup));
    ctx.slots.inject('shell.overlay', () => ctx.slots.register({
      name: 'shell.overlay', id: 'cua-permission-outcome', locale: NS, inject: () => face,
    }, PermissionToast));
  });
  const dispose = ctx.effect(function* () {
    yield transport.dispose;
    yield ui.dispose;
  }, 'cua-permissions.mount');
  try { await Promise.all([transport, ui]); } catch (error) { await dispose(); throw error; }
  return dispose;
}

/** index.ts: activate the optional Computer Use permission controls. */
export async function apply(ctx) {
  return mountCuaPermissions(ctx, cuaRemote);
}
