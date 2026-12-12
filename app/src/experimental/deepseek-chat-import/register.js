// Port of packages/experimental/deepseek-chat-import/src/client/index.ts + mount.ts: mount the generated
// `deepseekChatImport` Remote, then the `sidebar.session.action` layer that calls it. Same services, slot name, id,
// locale namespace and effect label as the original mountImport.
import remote from '../../gateway/remotes/owners/dsh-deepseek-chat-import.js';
import { de, en, es, fr, ja, NS, pt, ru, zh } from '../../ported/packages/experimental/deepseek-chat-import/src/client/locales.ts';
import { uploadArchive } from '../../client-modules/packages/experimental/deepseek-chat-import/src/client/upload.js';
import ImportSessionsAction from './ImportSessionsAction.svelte';

export const name = '@deepseek-ai/dsh-deepseek-chat-import';
/** Services the browser half reads. */
export const inject = ['remote', 'slots', 'locale', 'sessions'];

/** Register the dictionaries and the `sidebar.session.action` layer. */
function registerUi(ctx) {
  ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'deepseek-chat-import: dictionaries');
  const injected = {
    importArchive: async (file, workspaceId, onProgress, signal) => {
      try {
        const limits = await ctx.remote.deepseekChatImport.limits(signal);
        if (!limits.ok) return { ok: false, reason: 'unknown', message: limits.error.message };
        const limit = limits.value.maxUploadBytes;
        if (file.size > limit) return { ok: false, reason: 'too-large', message: `the file exceeds ${limit} bytes`, limit };
        const answer = await uploadArchive(file, workspaceId, onProgress, signal);
        if ('transport' in answer) return { ok: false, reason: 'upload-failed', message: answer.transport };
        // The pre-check limit above is not the Host's entry limit, so only that
        // check contributes a byte limit; a Host failure carries its own message.
        if (!answer.ok) return { ok: false, reason: answer.error.reason, message: answer.error.message };
        return { ok: true, result: answer.value };
      } finally {
        // Imported Sessions are written without a live Agent, so the list learns of them only by reloading,
        // including Sessions written before a failure or cancellation. A failed reload leaves the outcome intact.
        await ctx.sessions.refresh().catch((error) => { ctx.logger.warn('deepseek-chat-import: session list refresh failed', error); });
      }
    },
  };
  ctx.slots.inject('sidebar.session.action', () => ctx.slots.register({
    name: 'sidebar.session.action',
    id: 'deepseek-chat-import',
    locale: NS,
    inject: () => injected,
  }, ImportSessionsAction));
}

/**
 * Mount the generated Remote contribution, then the UI that calls it.
 * @returns disposer withdrawing the UI before the Remote namespace.
 */
export async function mountImport(ctx, contribution) {
  const unmountRemote = await ctx.remote.$mount(contribution);
  const ui = ctx.inject(['remote.deepseekChatImport', ...inject.slice(1)], registerUi);
  return async () => {
    await ui.dispose();
    await unmountRemote();
  };
}

/** index.ts: mount the import action and its Remote methods. */
export async function apply(ctx) {
  return await mountImport(ctx, remote);
}
