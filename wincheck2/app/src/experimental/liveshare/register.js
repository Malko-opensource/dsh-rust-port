// Port of packages/experimental/liveshare/src/client/index.ts: the owner's Session-scoped Share action, or the
// viewer page's own surfaces (session plugin, brand, model and permission seats, fork lineage marker), chosen by
// the page global the Relay's carrier installs. Same services, slot names, ids, orders, priorities and effect
// labels as the original face and its viewer plugins (viewer-brand/-model/-permission/-session-row.tsx).
import liveshareSharesRemote from '../../gateway/remotes/owners/dsh-experimental-liveshare.js';
import { de, en, es, fr, ja, NS, pt, ru, zh } from '../../client-modules/packages/experimental/liveshare/src/client/locales.js';
import { viewerCapabilities } from '../../ported/packages/experimental/liveshare/src/client/viewer-capabilities.ts';
import { setManagedShareOpener } from '../../ported/packages/experimental/liveshare/src/client/share-navigation.ts';
import { shareViewerAuthor } from '../../projected-ui/packages/experimental/liveshare/src/client/user-origin/values.js';
import { forgetOwnerDisplay, rememberOwnerIdentity } from './owner-display.js';
import { LIVESHARE_VIEWER_GLOBAL } from './shared.js';
import * as viewerSession from './viewer-session-plugin.js';
import SharedSessionOrigin from './SharedSessionOrigin.svelte';
import ShareAction from './ShareAction.svelte';
import ViewerBrandMark from './ViewerBrandMark.svelte';
import ViewerBrandName from './ViewerBrandName.svelte';
import ViewerForkMarker from './ViewerForkMarker.svelte';
import ViewerModelSeat from './ViewerModelSeat.svelte';
import ViewerPermissionSeat from './ViewerPermissionSeat.svelte';
import { VIEWER_SEAT_PRIORITY } from './ViewerSeat.svelte';

export const name = '@deepseek-ai/dsh-experimental-liveshare';
/** Required client services: dictionaries, the Remote carrier, and the header contribution. */
export const inject = ['slots', 'locale', 'remote'];

/** Rank of the viewer's brand seats, below the shipped brand's default rank 0 (viewer-brand.tsx). */
export const VIEWER_BRAND_PRIORITY = -10;

/** viewer-brand.tsx: the sidebar's brand seats carry the share. */
const viewerBrand = {
  name: 'liveshare-viewer-brand',
  inject: ['slots'],
  apply(ctx) {
    ctx.slots.inject('sidebar.brand.mark', () =>
      ctx.slots.inject('sidebar.brand.name', function* () {
        yield ctx.slots.register({ name: 'sidebar.brand.mark', priority: VIEWER_BRAND_PRIORITY }, ViewerBrandMark);
        yield ctx.slots.register({ name: 'sidebar.brand.name', priority: VIEWER_BRAND_PRIORITY, locale: NS }, ViewerBrandName);
      }));
  },
};

/** viewer-model.tsx: the composer's model seat states the Session's model and effort. */
const viewerModel = {
  name: 'liveshare-viewer-model',
  inject: ['slots', 'sessions', 'remote', 'remote.session'],
  apply(ctx) {
    ctx.inject(['slots', 'sessions', 'remote', 'remote.session'], (scope) => {
      scope.slots.inject('conversation.input.model', () => scope.slots.register({
        name: 'conversation.input.model',
        priority: VIEWER_SEAT_PRIORITY,
        locale: NS,
        inject: (sessionId) => ({
          selection: scope.sessions.binding(sessionId)?.session.projections.faceOf('modelSelection'),
          catalog: async () => {
            const response = await scope.remote.session.modelCatalog();
            return response.ok ? { default: response.value.default, groups: response.value.groups } : undefined;
          },
        }),
      }, ViewerModelSeat));
    });
  },
};

/** viewer-permission.tsx: the composer's permission seat states the share's tier. */
const viewerPermission = {
  name: 'liveshare-viewer-permission',
  inject: ['slots'],
  apply(ctx) {
    ctx.inject(['slots'], (scope) => {
      scope.slots.inject('conversation.input.permission', () => scope.slots.register({
        name: 'conversation.input.permission',
        priority: VIEWER_SEAT_PRIORITY,
        locale: NS,
        inject: (_sessionId) => ({ capabilities: viewerCapabilities }),
      }, ViewerPermissionSeat));
    });
  },
};

/** viewer-session-row.tsx: the sidebar row's branch lineage marker. */
const viewerSessionRow = {
  name: 'liveshare-viewer-session-row',
  inject: ['slots', 'locale'],
  apply(ctx) {
    ctx.effect(() => ctx.slots.inject('sidebar.session.row.leading', () => ctx.slots.register({
      name: 'sidebar.session.row.leading', id: 'liveshare.fork', locale: NS,
    }, ViewerForkMarker)), 'liveshare: branch lineage marker');
  },
};

/** Viewer-page plugins, each mounted with its own service requirements. */
const VIEWER_PLUGINS = [viewerSession, viewerBrand, viewerModel, viewerPermission, viewerSessionRow];

function isViewerPage() {
  return globalThis[LIVESHARE_VIEWER_GLOBAL] !== undefined;
}

/**
 * Register Liveshare dictionaries and the shared-session origin seat, then the owner's Session Header utility
 * or the viewer surfaces.
 */
export async function apply(ctx) {
  ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'liveshare: browser dictionaries');
  ctx.slots.inject('conversation.chat.user.before', () => ctx.slots.register({
    name: 'conversation.chat.user.before',
    locale: NS,
    select: owner => shareViewerAuthor(owner.source) ?? null,
  }, SharedSessionOrigin));
  if (isViewerPage()) {
    for (const plugin of VIEWER_PLUGINS) ctx.plugin(plugin);
    return async () => {};
  }
  const workspace = ctx.get('uiWorkspace');
  if (workspace !== undefined) {
    setManagedShareOpener((sessionId) => { workspace.openSession(sessionId); });
  }
  const transport = ctx.plugin(async (owner) => {
    await owner.remote.$mount(liveshareSharesRemote);
    owner.inject(['remote.liveshareShares'], (scope) => {
      const shares = scope.remote.liveshareShares;
      void rememberOwnerIdentity(shares);
      ctx.effect(() => () => { forgetOwnerDisplay(); }, 'liveshare.ownerDisplay');
      scope.slots.inject(
        'conversation.session.header.utilities',
        () => scope.slots.register({
          name: 'conversation.session.header.utilities',
          id: 'liveshare-share',
          order: -7,
          locale: NS,
          inject: () => ({ shares }),
        }, ShareAction),
      );
    });
  });
  await transport;
  return async () => {
    await transport.dispose();
    setManagedShareOpener(undefined);
  };
}
