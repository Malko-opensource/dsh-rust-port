// Port of packages/client/ui-approval/src/client/index.ts @ 841f76d: the browser approval consumer over the existing
// scoped Remote Event waterfall. Package '@deepseek-ai/dsh-client-ui-approval' (client entry).
import ApprovalPanel from './ApprovalPanel.svelte';
import { registerApprovalCard, registerApprovalLocale, NS } from './index.js';
import { PendingApproval } from '../client-modules/packages/client/ui-approval/src/client/contract/slots.js';

/** Required services: Agent scopes, Remote Events, Session UI, Slot registry, and copy (index.ts:27). */
export const inject = ['sessions', 'remote', 'uiSession', 'slots', 'locale'];

/* Approval and Question intentionally mirror one Remote waterfall lifecycle (index.ts:36-71). */
/**
 * Present one request until the user answers or its lifetime ends.
 * @param ctx - client root context.
 * @param owner - the scoped Context the Remote Event listener was called with.
 * @param request - Host approval request projected through the Remote Event.
 * @param next - the next waterfall listener.
 * @param registerPendingInteraction - this plugin's pending-interaction publisher.
 * @returns the decision, or the next listener's outcome.
 */
async function answerApproval(ctx, owner, request, next, registerPendingInteraction) {
  const sessionId = ctx.sessions.scopeOf(owner);
  if (sessionId === undefined) return next();
  const pending = new PendingApproval(sessionId, {
    toolName: request.toolName,
    ...(request.callId === undefined
      ? {}
      : { callId: request.callId }),
    ...(request.reason === undefined ? {} : { reason: request.reason }),
    ...(request.displayReason === undefined ? {} : { displayReason: request.displayReason }),
    ...(request.signal === undefined ? {} : { signal: request.signal }),
  });
  const completed = Promise.withResolvers();
  const remove = registerPendingInteraction(pending, async () => {
    pending.delegate();
    await completed.promise;
  });
  try {
    try {
      return await pending.result;
    } catch (error) {
      if (pending.isDelegation(error)) return await next();
      throw error;
    }
  } finally {
    remove();
    completed.resolve();
  }
}

/**
 * Install approval copy and the scoped waterfall consumer (index.ts:79-106).
 * @param ctx - Client root context.
 */
export function apply(ctx) {
  registerApprovalLocale(ctx);
  ctx.inject(['shortcuts'], (scope) => {
    const t = ctx.locale.bind(NS);
    scope.effect(() => scope.shortcuts.registerFixed({
      id: 'approval.allow', label: () => t('allow'), keys: ['Enter'], bindings: [{ code: 'Enter', modifiers: [] }], group: 'approval',
    }), 'ui-approval: fixed allow reference');
    scope.effect(() => scope.shortcuts.registerFixed({
      id: 'approval.reject', label: () => t('reject'), keys: ['Esc'], bindings: [{ code: 'Escape', modifiers: [] }], group: 'approval',
    }), 'ui-approval: fixed reject reference');
  });
  const registerPendingInteraction = ctx.uiSession.registerPendingInteraction(
    () => 0,
  );
  registerApprovalCard(ctx);
  ctx.slots.inject('conversation.composer', () => ctx.slots.register({
    name: 'conversation.composer',
    priority: 1,
    select: ({ pendingInteraction }) =>
      pendingInteraction instanceof PendingApproval ? pendingInteraction : null,
    locale: NS,
    inject: () => ({
      resolveReason: (reason) => ctx.locale.resolveText(reason),
    }),
  }, ApprovalPanel));
  ctx.remote.$on('approval/request', function (request, next) {
    return answerApproval(ctx, this, request, next, registerPendingInteraction);
  });
}
