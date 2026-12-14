// Port of client-ui-cot-translation/src/client/index.ts + mount.ts: the optional controller Remote contribution, the
// reasoning body translation and the bundle's preference form. Same services, slots, keys and effect labels.
import remote from '../../gateway/remotes/owners/dsh-experimental-client-ui-cot-translation.js';
import { createSnapshotStore } from '../../ported/packages/client/store/src/index.ts';
import { de, en, es, fr, ja, NS, pt, ru, zh } from '../../client-modules/packages/experimental/client-ui-cot-translation/src/client/locales.js';
import { TranslationPreferencesForm } from './preferences-form.js';
import TranslationBody from './TranslationBody.svelte';
import TranslationSettings from './TranslationSettings.svelte';

export const name = '@deepseek-ai/dsh-experimental-client-ui-cot-translation';
/** Services required to mount the optional Remote and UI contributions. */
export const inject = ['remote', 'slots', 'locale', 'configForms'];

async function registerUi(ctx, lifetime) {
  let readTask;
  let updating;
  let revision = 0, lastReadRevision = -1, acceptedRevision = -1;
  const isDisposed = () => lifetime.signal.aborted || ctx.fiber.uid === null;
  ctx.effect(() => async () => {
    lifetime.abort();
    await Promise.allSettled([readTask, updating]);
  }, 'cot-translation: metadata queries');
  const invalidate = () => { revision += 1; refresh(); };
  ctx.effect(() => [
    ctx.remote.$on('settings/document-updated', invalidate),
    ctx.remote.$on('llm/adapters-updated', invalidate),
    ctx.remote.$on('deepseek-account/session-expired', invalidate),
    ctx.remote.$on('deepseek-account/model-sign-in-required', invalidate),
    ctx.remote.$on('credentials/record-updated', invalidate),
    ctx.remote.$on('credentials/reference-updated', invalidate),
  ]);
  ctx.on('connection/reset', invalidate);
  const read = async () => {
    while (true) {
      const observed = revision;
      lastReadRevision = observed;
      readTask = ctx.remote.cotTranslation.limits(lifetime.signal);
      const result = await readTask;
      if (isDisposed()) return undefined;
      if (observed === revision) return result;
    }
  };
  let initial;
  try { initial = await read(); } catch (error) {
    if (isDisposed()) return;
    throw error;
  }
  if (initial === undefined) return;
  if (!initial.ok) throw initial.error;
  const preferences = createSnapshotStore(initial.value.preferences);
  const translationLimit = createSnapshotStore(initial.value.maxTextChars);
  const availableProviders = createSnapshotStore(initial.value.availableProviders);
  acceptedRevision = lastReadRevision;
  function refresh() {
    if (updating !== undefined || acceptedRevision < 0 || isDisposed()) return;
    updating = (async () => {
      try {
        const result = await read();
        if (result?.ok) {
          preferences.set(result.value.preferences);
          translationLimit.set(result.value.maxTextChars);
          availableProviders.set(result.value.availableProviders);
          acceptedRevision = lastReadRevision;
        }
      } catch (_error) {
        if (!isDisposed()) ctx.logger.warn('cot-translation: could not refresh Host preferences and request limits');
      }
    })().finally(() => {
      updating = undefined;
      if (revision !== lastReadRevision && !isDisposed()) refresh();
    });
  }
  const scope = ctx.configForms.get('cot-translation');
  ctx.effect(() => scope.subscribe(invalidate));
  ctx.effect(() => ctx.locale.register(NS, { en, zh, ja, es, fr, de, ru, pt }));
  const form = new TranslationPreferencesForm(scope);
  ctx.effect(() => () => { form.dispose(); });
  const injected = (sessionId) => ({
    hooks: { preferences, translationLocale: ctx.locale, translationLimit },
    translate: async (request, signal) => {
      if (acceptedRevision !== revision) refresh();
      while (updating !== undefined) await updating;
      signal.throwIfAborted();
      const accepted = preferences.getSnapshot();
      if (isDisposed() || acceptedRevision !== revision || request.provider !== accepted.provider
        || (accepted.targetLanguage !== 'auto' && request.targetLanguage !== accepted.targetLanguage)
        || request.text.length > translationLimit.getSnapshot()) throw new Error('Translation preferences or limits changed');
      const result = await ctx.remote.cotTranslation.translate({ ...request, sessionId }, signal);
      if (!result.ok) throw result.error;
      return result.value;
    },
  });
  ctx.slots.inject('conversation.chat.reasoning.body', () => ctx.slots.register({
    name: 'conversation.chat.reasoning.body', locale: NS,
    inject: injected,
  }, TranslationBody));
  ctx.slots.inject('plugins.bundle.config', () => ctx.slots.register({
    name: 'plugins.bundle.config', key: '@deepseek-ai/dsh-experimental-cot-translation-bundle', locale: NS,
    inject: () => {
      const face = form.inject();
      return { ...face, hooks: { ...face.hooks, availableProviders }, refreshProviders: invalidate };
    },
  }, TranslationSettings));
}

/**
 * Mount Session-bound translation and withdraw UI before its generated Remote.
 * @returns disposer that removes both contributions.
 */
export async function mountTranslation(ctx, contribution = remote) {
  const lifetime = new AbortController();
  // Effect cleanup waits for pending setup; uid clearance cancels its query first.
  ctx.on('internal/plugin', (fiber) => { if (fiber === ctx.fiber && fiber.uid === null) lifetime.abort(); });
  ctx.effect(() => () => { lifetime.abort(); }, 'cot-translation: query cancellation');
  const unmountRemote = await ctx.remote.$mount(contribution);
  const ui = ctx.inject(['remote.cotTranslation', ...inject.slice(1)], child => registerUi(child, lifetime));
  try { await ui; } catch (error) { await ui.dispose(); await unmountRemote(); throw error; }
  return async () => { await ui.dispose(); await unmountRemote(); };
}

/** Mount the experimental reasoning presentation and its Remote methods; returns the joint disposer. */
export async function apply(ctx) { return await mountTranslation(ctx, remote); }
