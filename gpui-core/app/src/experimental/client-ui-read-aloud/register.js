// Port of client-ui-read-aloud/src/client/index.ts + mount.ts: the optional read-aloud Remote contribution, the
// assistant message action, the composer notice and the bundle details section. Same services, slots, ids and orders.
import readAloudRemote from '../../gateway/remotes/owners/dsh-read-aloud.js';
import { createSnapshotStore } from '../../ported/packages/client/store/src/index.ts';
import { de, en, es, fr, ja, NS, pt, ru, zh } from '../../client-modules/packages/experimental/client-ui-read-aloud/src/client/locales.js';
import { createPcmPlayer } from '../../client-modules/packages/experimental/client-ui-read-aloud/src/client/player.js';
import { Reader } from '../../client-modules/packages/experimental/client-ui-read-aloud/src/client/reader.js';
import { observeStatus } from '../../client-modules/packages/experimental/client-ui-read-aloud/src/client/status.js';
import ReadAloudAction from './ReadAloudAction.svelte';
import ReadAloudNotice from './ReadAloudNotice.svelte';
import ReadAloudSettings from './ReadAloudSettings.svelte';

export const name = '@deepseek-ai/dsh-client-ui-read-aloud';
export const inject = ['remote', 'slots', 'locale'];

/** Package whose bundle details carry the read-aloud section. */
const BUNDLE = '@deepseek-ai/dsh-read-aloud-bundle';

function registerUi(ctx) {
  ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }));
  const status = observeStatus(ctx);
  ctx.effect(() => status.dispose);
  const reader = new Reader({
    plan: async (target, signal) => {
      const result = await ctx.remote.readAloud.plan(target, signal);
      if (!result.ok) throw result.error;
      return result.value;
    },
    synthesize: (request, signal) => ctx.remote.readAloud.synthesize(request, signal),
    sample: (request, signal) => ctx.remote.readAloud.sample(request, signal),
    createPlayer: () => createPcmPlayer(),
  });
  ctx.effect(() => () => { reader.dispose(); });
  // The account UI provides sign-in only while the current Peer may watch the account.
  const accountSignIn = createSnapshotStore(false);
  ctx.inject(['accountSignIn'], (scope) => {
    scope.effect(() => {
      accountSignIn.set(true);
      return () => { accountSignIn.set(false); };
    }, 'read-aloud: account sign-in presence');
  });
  ctx.slots.inject('conversation.chat.assistant-actions', () => ctx.slots.register({
    name: 'conversation.chat.assistant-actions', id: 'read-aloud', order: 20, locale: NS,
    inject: (sessionId) => ({
      hooks: { reader: reader.state, readAloudStatus: status.state },
      toggle: (messageId) => { reader.toggle({ sessionId, messageId }); },
    }),
  }, ReadAloudAction));
  ctx.slots.inject('conversation.input.overlay', () => ctx.slots.register({
    name: 'conversation.input.overlay', id: 'read-aloud-notice', order: 3, locale: NS,
    inject: (sessionId) => ({
      hooks: { reader: reader.state },
      leave: () => { reader.leave(sessionId); },
      dismissNotice: (seq) => { reader.dismissNotice(seq); },
    }),
  }, ReadAloudNotice));
  // One set of verbs for every rendering of the details, so the section's exit effect runs once per mount.
  const settings = {
    hooks: { readAloudStatus: status.state, reader: reader.state, accountSignIn },
    signIn: () => { ctx.get('accountSignIn')?.open(); },
    configure: async (voice) => {
      const result = await ctx.remote.readAloud.configure({ voice });
      if (!result.ok) throw result.error;
    },
    toggleSample: (sample) => { reader.toggleSample(sample); },
    stopSample: () => { reader.stopSample(); },
    dismissSampleNotice: (seq) => { reader.dismissSampleNotice(seq); },
  };
  ctx.slots.inject('plugins.bundle.config', () => ctx.slots.register({
    name: 'plugins.bundle.config', key: BUNDLE, locale: NS, inject: () => settings,
  }, ReadAloudSettings));
}

/**
 * Mount this experimental namespace without adding it to stable API Remotes.
 * @returns disposer joining UI and Remote withdrawal.
 */
export async function mountReadAloud(ctx, contribution = readAloudRemote) {
  const disposeRemote = await ctx.remote.$mount(contribution);
  const ui = ctx.inject(['remote.readAloud', 'slots', 'locale'], registerUi);
  try { await ui; } catch (error) { await ui.dispose(); await disposeRemote(); throw error; }
  return async () => { await ui.dispose(); await disposeRemote(); };
}

/** Activate the experimental read-aloud contribution; returns the complete UI and Remote disposer. */
export async function apply(ctx) {
  return await mountReadAloud(ctx, readAloudRemote);
}
