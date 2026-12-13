// Port of packages/experimental/client-ui-sidechat/src/client/index.ts: `/side` forks the conversation at its latest
// completed Turn into the right Sidebar. Same services, slots, ids and effect labels as the original plugin.
import { IconCompareSplitOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { de, en, es, fr, ja, NS, pt, ru, zh } from '../../client-modules/packages/experimental/client-ui-sidechat/src/client/locales.js';
import { parseSidechatAddress, SIDECHAT_ADDRESS, sidechatResourceProvider } from '../../client-modules/packages/experimental/client-ui-sidechat/src/client/resource.js';
import { SidechatControl } from './control.js';
import SidechatConversation from './SidechatConversation.svelte';
import SidechatTab from './SidechatTab.svelte';
import SidechatTitle from './SidechatTitle.svelte';
import SidechatToast from './SidechatToast.svelte';

export const name = '@deepseek-ai/dsh-client-ui-sidechat';
/** Services used by the side conversation plugin. */
export const inject = ['slots', 'locale', 'sessions', 'resources', 'sidebarRight', 'sidebarRightTabs', 'commandUi'];

export function apply(ctx) {
  const id = '@deepseek-ai/dsh-client-ui-sidechat';
  ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'sidechat: dictionaries');
  const control = new SidechatControl(ctx);
  ctx.effect(() => () => { control.dispose(); }, 'sidechat: in-flight forks');
  const t = ctx.locale.bind(NS);
  ctx.effect(() => ctx.commandUi.register({
    name: 'side', label: () => t('command'), description: () => t('command.description'), icon: IconCompareSplitOutlineRegular,
    available: () => true,
    ui: { kind: 'action', run: (session) => { control.fork(session.sessionId); } },
  }), 'sidechat: /side command');
  ctx.effect(() => ctx.slots.inject('shell.overlay', () => ctx.slots.register({
    name: 'shell.overlay', id: 'sidechat.notice', locale: NS,
    inject: () => ({ hooks: { notice: control.notice }, dismiss: () => { control.dismiss(); } }),
  }, SidechatToast)), 'sidechat: failure notice');
  ctx.effect(() => ctx.resources.register(sidechatResourceProvider(ctx.sessions)), 'sidechat: child resources');
  ctx.effect(() => ctx.sidebarRightTabs.register({
    id, kind: 'sidechat',
    patterns: [`${SIDECHAT_ADDRESS}**`],
    canOpen: address => parseSidechatAddress(address) !== undefined,
    title: () => t('title'),
  }), 'sidechat: tab type');
  ctx.effect(() => ctx.slots.inject('sidebar.right.pane.tab', () => ctx.slots.register({
    name: 'sidebar.right.pane.tab', key: id, locale: NS,
    children: { 'sidechat.conversation': { kind: 'single', scope: 'session' } },
  }, SidechatTab)), 'sidechat: tab body');
  ctx.effect(() => ctx.slots.inject('sidechat.conversation', () => ctx.slots.register({
    name: 'sidechat.conversation',
  }, SidechatConversation)), 'sidechat: embedded Conversation');
  ctx.effect(() => ctx.slots.inject('sidebar.right.pane.tab.title', () => ctx.slots.register({
    name: 'sidebar.right.pane.tab.title', key: id, locale: NS,
  }, SidechatTitle)), 'sidechat: tab title');
}
