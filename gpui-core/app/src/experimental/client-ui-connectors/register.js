/**
 * Port of client-ui-connectors/src/client/index.ts + mount.ts: the Connectors tab on the Plugins page, the custom MCP
 * servers section, and its add action, over the generated `connectors` Remote.
 */
import remote from '../../gateway/remotes/owners/dsh-client-ui-connectors.js';
import { ConnectorsController } from '../../client-modules/packages/experimental/client-ui-connectors/src/client/connectors-store.js';
import { CustomServersController } from '../../client-modules/packages/experimental/client-ui-connectors/src/client/custom-servers-store.js';
import { en, ja, es, fr, de, ru, pt, zh } from '../../ported/packages/experimental/client-ui-connectors/src/client/locales.ts';
import AddServerAction from './AddServerAction.svelte';
import ConnectorsTab from './ConnectorsTab.svelte';
import CustomServersSection from './CustomServersSection.svelte';

/** Dictionary namespace owned by this plugin. */
const NS = 'connectors';
/** The tab's id in `plugins.tab`. */
const TAB = 'connectors';
/** The add action's id in `connectors.actions`. */
const ADD_SERVER = 'add-server';

/** Services the tab and its state reads need. */
export const inject = ['slots', 'locale', 'remote', 'remote.pluginManager'];

/**
 * The client release the Install action pins connectors to. The original's bundler inlines `process.env.DSH_CLIENT_VERSION`,
 * the workspace's package version; Vite only exposes `VITE_*` variables, so this build carries the same pinned release
 * as a literal, like CurrentVersionRow.svelte and SidebarRoot.svelte do.
 */
export const CLIENT_VERSION = '0.2.3-alpha.3';

/**
 * Contribute the Connectors tab and follow the Host's bundle changes, then mount the `connectors` Remote and add the
 * custom servers section with its add action once the manager's Remote exists.
 * @param ctx - the client plugin context.
 * @param contribution - the generated `connectors` Remote definitions.
 * @returns the disposer that withdraws the section and its add action before their Remote.
 */
export async function mountConnectors(ctx, contribution = remote, version = CLIENT_VERSION) {
  ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'connectors: dictionaries');
  const controller = new ConnectorsController(ctx);
  ctx.effect(() => () => { controller.dispose(); }, 'connectors: controller');
  ctx.effect(() => {
    const disposers = [
      ctx.remote.$on('plugin-manager/changed', () => { controller.changed(); }),
      ctx.on('connection/reset', () => { controller.changed(); }),
    ];
    return () => { for (const dispose of disposers) dispose(); };
  }, 'connectors: host invalidations');
  const face = controller.face(version);
  const t = ctx.locale.bind(NS);
  ctx.slots.inject('plugins.tab', () => ctx.slots.register({
    name: 'plugins.tab', id: TAB, label: () => t('title'), locale: NS, inject: () => face,
    children: { 'connectors.actions': { kind: 'list', scope: 'root' }, 'connectors.custom': { kind: 'single', scope: 'root' } },
  }, ConnectorsTab));
  const unmountRemote = await ctx.remote.$mount(contribution);
  // A profile without the MCP manager keeps the tab without the section and its add action.
  const custom = ctx.inject(['remote.connectors', 'remote.mcpManager'], (scope) => {
    const servers = new CustomServersController(scope);
    scope.effect(() => async () => { await servers.dispose(); }, 'connectors: custom servers');
    const section = servers.face();
    scope.slots.inject('connectors.custom', () => scope.slots.register({
      name: 'connectors.custom', locale: NS, inject: () => section,
    }, CustomServersSection));
    scope.slots.inject('connectors.actions', () => scope.slots.register({
      name: 'connectors.actions', id: ADD_SERVER, locale: NS, inject: () => section,
    }, AddServerAction));
  });
  return async () => {
    await custom.dispose();
    await unmountRemote();
  };
}

/** Client plugin entry: contribute the tab, its custom servers section, and the section's add action. */
export async function apply(ctx) {
  return await mountConnectors(ctx);
}
