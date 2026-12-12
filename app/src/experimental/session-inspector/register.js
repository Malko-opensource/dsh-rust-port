// Port of packages/experimental/session-inspector/src/client/index.ts + views/index.ts: the Session Inspector Log
// sidebar tab. Same plugin services, tab id/kind/guide, slot name/key/locale, effect labels and per-binding model
// cache as the original. View.svelte replaces the React SessionInspectorView.
import { de, en, es, fr, ja, NS, pt, ru, zh } from '../../client-modules/packages/experimental/session-inspector/src/client/locales.js';
import { ChatNodeModel } from '../../client-modules/packages/experimental/session-inspector/src/client/views/chat-node/model.js';
import { mainChatRoot } from '../../client-modules/packages/experimental/session-inspector/src/client/views/chat-node/dom.js';
import { resolveChatRevealTargets } from '../../client-modules/packages/experimental/session-inspector/src/client/views/chat-node/reveal-target.js';
import { InspectorChatPicker } from '../../client-modules/packages/experimental/session-inspector/src/client/views/chat-node/picker.js';
import { sessionLogChatTarget } from '../../client-modules/packages/experimental/session-inspector/src/client/views/session-log/chat-target.js';
import { SessionLogModel } from './session-log-model.js';
import SessionInspectorView from './View.svelte';

export const name = '@deepseek-ai/dsh-experimental-session-inspector';
/** Services required to register the localized Session-bound sidebar tab; uiResponsive owns the view's useMediaQuery prop. */
export const inject = ['slots', 'locale', 'sessions', 'uiSession', 'uiConversation', 'sidebarRightTabs', 'uiResponsive'];

export function apply(ctx) {
  ctx.effect(() => ctx.locale.register(NS, { en, zh, ja, es, fr, de, ru, pt }), 'session-inspector: dictionaries');
  registerInspectorTab(ctx);
}

/** views/index.ts registerInspectorTab: the Sidebar page and its Session-scoped sources. */
export function registerInspectorTab(ctx) {
  let activePicker;
  let disposed = false;
  ctx.effect(() => () => { disposed = true; activePicker?.dispose(); }, 'session-inspector: chat picker');
  const t = ctx.locale.bind(NS);
  const id = '@deepseek-ai/dsh-experimental-session-inspector';
  ctx.effect(() => ctx.sidebarRightTabs.register({
    id, kind: 'session-inspector-log', title: () => t('tab.title'),
    guide: [{ id: 'open', order: 60, title: () => t('tab.title'), description: () => t('tab.description') }],
  }), 'session-inspector: sidebar tab');
  const models = new WeakMap();
  ctx.slots.inject('sidebar.right.pane.tab', () => ctx.slots.register({
    name: 'sidebar.right.pane.tab', key: id, locale: NS,
    inject: (sessionId) => {
      const binding = ctx.sessions.binding(sessionId);
      if (binding === undefined) throw new Error(`session-inspector: unknown Session ${sessionId}`);
      let sources = models.get(binding);
      if (sources === undefined) {
        const conversation = ctx.uiConversation.binding(binding);
        const chat = new ChatNodeModel(conversation);
        const log = new SessionLogModel(binding.eventSource);
        const chatRoot = () => ctx.uiSession.adapter.current.getSnapshot().key === sessionId ? mainChatRoot() : undefined;
        sources = { hooks: { chatRows: chat, logRows: log }, keyedHooks: { chatRecord: chat.row, logRecord: log.row },
          chatRoot, pickChat: (owner, picked, cancelled) => {
            if (disposed) return undefined;
            activePicker?.cancel();
            const picker = new InspectorChatPicker(chatRoot, owner, picked, cancelled, () => {
              if (activePicker === picker) activePicker = undefined;
            });
            if (!picker.start()) return undefined;
            activePicker = picker;
            return () => { picker.dispose(); };
          },
          resolveChatTargets: target => resolveChatRevealTargets(target, conversation.snapshot.getSnapshot().views.get('chat')?.nodes.values() ?? []),
          recordType: (key, mode) => (mode === 'chat-node' ? chat.row(key) : log.row(key))?.getSnapshot()?.type,
          loadOlder: () => binding.session.loadOlder(), objects: chat.objects(sessionId), logChatTarget: (key) => {
            const anchor = log.chatAnchor(key);
            if (anchor === undefined) return undefined;
            return sessionLogChatTarget(anchor);
          }, pickRow: (target, mode) => {
            if (mode === 'chat-node') return chat.pick(target);
            const snapshot = conversation.snapshot.getSnapshot();
            const groups = snapshot.views.grouped('chat');
            const reference = target.groupKey === undefined ? undefined
              : groups?.entries.find(entry => entry.kind === 'group' && entry.key === target.groupKey);
            const group = reference?.kind === 'group' ? groups?.groupSource(reference.key).getSnapshot() : undefined;
            const nodeKey = target.nodeKey ?? group?.members[0]?.key;
            const node = nodeKey === undefined ? undefined : snapshot.views.get('chat')?.nodes.get(nodeKey);
            const location = node?.location;
            return log.pick({ ...target, ...node === undefined ? {} : { anchorSeq: node.anchorSeq, nodeKind: node.kind },
              ...location?.kind === 'turn' || location?.kind === 'step' ? { turn: location.turn.turn } : {},
              ...location?.kind === 'step' ? { step: location.step.step } : {} });
          } };
        models.set(binding, sources);
      }
      return sources;
    },
  }, SessionInspectorView));
}
