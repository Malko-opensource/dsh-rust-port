// Port of client-ui-voice-input/src/client/index.ts + mount.ts: the optional speech Remote contribution, the composer
// microphone activity, the bundle's preparation settings and its activation guidance. Same services, slots and keys.
import speechRemote from '../../gateway/remotes/owners/dsh-experimental-api-speech-to-text.js';
import { createSnapshotStore } from '../../ported/packages/client/store/src/index.ts';
import { Recording } from '../../ported/packages/experimental/client-ui-voice-input/src/client/audio.ts';
import { createMicrophoneDeviceStore } from '../../ported/packages/experimental/client-ui-voice-input/src/client/microphone-device.ts';
import { de, en, es, fr, ja, NS, pt, ru, zh } from '../../client-modules/packages/experimental/client-ui-voice-input/src/client/locales.js';
import { observeReadiness } from '../../client-modules/packages/experimental/client-ui-voice-input/src/client/readiness.js';
import VoiceInput from './VoiceInput.svelte';
import VoicePreparation from './VoicePreparation.svelte';
import VoiceSetupPrompt from './VoiceSetupPrompt.svelte';

export const name = '@deepseek-ai/dsh-experimental-client-ui-voice-input';
export const inject = ['remote', 'slots', 'locale'];
const BUNDLE = '@deepseek-ai/dsh-experimental-voice-input-bundle';

function registerUi(ctx) {
  ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }));
  const recordings = new Set();
  const microphone = createMicrophoneDeviceStore();
  const readiness = observeReadiness(ctx);
  ctx.effect(() => readiness.dispose);
  ctx.effect(() => async () => { await Promise.all([...recordings].map(recording => recording.dispose())); });
  // The Plugins page provides its navigation only while the current Peer may use it.
  const pluginNavigation = createSnapshotStore(false);
  ctx.inject(['pluginNavigation'], (scope) => {
    scope.effect(() => {
      pluginNavigation.set(true);
      return () => { pluginNavigation.set(false); };
    }, 'voice-input: plugin navigation presence');
  });
  // The account UI provides sign-in only while the current Peer may watch the account.
  const accountSignIn = createSnapshotStore(false);
  ctx.inject(['accountSignIn'], (scope) => {
    scope.effect(() => {
      accountSignIn.set(true);
      return () => { accountSignIn.set(false); };
    }, 'voice-input: account sign-in presence');
  });
  const actions = {
    openSettings: () => { ctx.get('pluginNavigation')?.openBundle(BUNDLE); },
    signIn: () => { ctx.get('accountSignIn')?.open(); },
    hooks: { speechReadiness: readiness.state, microphoneDevice: microphone, pluginNavigation, accountSignIn },
    selectMicrophone: (device) => { microphone.set(device); },
    createRecording: () => {
      const recording = new Recording(() => { recordings.delete(recording); }, microphone.getSnapshot().id);
      recordings.add(recording);
      return recording;
    },
    transcribe: async (request, signal) => await ctx.remote.speech.transcribe(request, signal),
    configure: async (patch) => { const result = await ctx.remote.speech.configure(patch); if (!result.ok) throw result.error; },
    prepare: async (providerId, options) => {
      const result = await ctx.remote.speech.prepare(providerId, options); if (!result.ok) throw result.error;
    },
    cancelPreparation: async (providerId) => {
      const result = await ctx.remote.speech.cancelPreparation(providerId); if (!result.ok) throw result.error;
    },
  };
  ctx.slots.inject('conversation.input.activity', () => ctx.slots.register({
    name: 'conversation.input.activity', locale: NS, inject: () => actions,
  }, VoiceInput));
  ctx.slots.inject('plugins.bundle.config', () => ctx.slots.register({ name: 'plugins.bundle.config',
    key: BUNDLE, locale: NS, inject: () => actions,
  }, VoicePreparation));
  ctx.slots.inject('plugins.bundle.activation', () => ctx.slots.register({ name: 'plugins.bundle.activation',
    key: BUNDLE, locale: NS, inject: () => actions,
  }, VoiceSetupPrompt));
}

/**
 * Mount this experimental namespace without adding it to stable API Remotes.
 * @returns disposer joining UI and Remote withdrawal.
 */
export async function mountVoiceInput(ctx, contribution = speechRemote) {
  const disposeRemote = await ctx.remote.$mount(contribution);
  const ui = ctx.inject(['remote.speech', 'slots', 'locale'], registerUi);
  try { await ui; } catch (error) { await ui.dispose(); await disposeRemote(); throw error; }
  return async () => { await ui.dispose(); await disposeRemote(); };
}

/** Activate the experimental microphone contribution; returns the complete UI and Remote disposer. */
export async function apply(ctx) {
  return await mountVoiceInput(ctx, speechRemote);
}
