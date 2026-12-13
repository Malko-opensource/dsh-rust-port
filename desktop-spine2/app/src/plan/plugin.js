// Port of packages/client/ui-plan/src/client/index.ts @ 841f76d (client entry of '@deepseek-ai/dsh-client-ui-plan');
// types erased. The non-React modules are the carried client-modules copies (plan, plan-definition, plan-resource,
// review-preview, failure-line), whose runtime matches the original; the review store and dictionaries are the carried
// app/src/ported copies.
/** Plan-mode control, persistent Chat cards, and Session-backed sidebar previews. */
import {extractMarkdownPlainText} from '../markdown/generated/plain-text.js';
import {randomUUID} from '../ported/packages/util/crypto/src/browser-base64.js';
import {PlanCards, PlanReviewOpen} from './PlanCard.js';
import {PlanPreview, PlanTitle} from './PlanPreview.js';
import {planDefinition} from '../client-modules/packages/client/ui-plan/src/client/plan-definition.js';
import {planResourceProvider} from '../client-modules/packages/client/ui-plan/src/client/plan-resource.js';
import {planAddress, parsePlanAddress} from '../client-modules/packages/client/ui-plan/src/client/plan.js';
import {isReviewPreviewAddress, reviewPreviewAddress} from '../client-modules/packages/client/ui-plan/src/client/review-preview.js';
import {createPlanReviewStore} from '../ported/packages/client/ui-plan/src/client/review-store.ts';
import {PlanChip} from './PlanModeControl.js';
import {en, ja, es, fr, de, ru, pt, zh} from '../ported/packages/client/ui-plan/src/client/locales.ts';

export const name = '@deepseek-ai/dsh-client-ui-plan';

/** Dictionary namespace owned by this plugin. */
const NS = 'plan';

/** Services for plan controls, Conversation projection, and resource navigation. */
export const inject = ['slots', 'remote', 'remote.commands', 'remote.session', 'sessions', 'locale', 'uiConversation', 'resources', 'sidebarRight', 'sidebarRightTabs'];

/**
 * Register plan controls, permanent Chat cards, and sidebar document reading.
 * @param ctx - client root context.
 */
export function apply(ctx) {
  ctx.effect(() => ctx.locale.register(NS, {zh, en, ja, es, fr, de, ru, pt}), 'ui-plan: dictionaries');

  const previewId = '@deepseek-ai/dsh-client-ui-plan';
  const t = ctx.locale.bind(NS);
  ctx.effect(() => ctx.uiConversation.events.register(planDefinition), 'ui-plan: conversation definition');
  ctx.effect(() => ctx.resources.register(planResourceProvider(ctx.remote.session)), 'ui-plan: resources');
  ctx.effect(() => ctx.sidebarRightTabs.register({
    id:previewId, kind:'plan', patterns:['dsh-resource://plan/**', 'dsh-resource://plan-review/**'], priority:'builtin',
    canOpen:address => parsePlanAddress(address) !== undefined || isReviewPreviewAddress(address),
    title:() => t('preview.title'),
  }), 'ui-plan: sidebar type');
  const open = (sessionId) => ({
    openPlan:(callId) => {
      const child = ctx.sessions.subagentAddress(sessionId);
      const session = child === undefined ? {kind:'session', sessionId} : {kind:'subagent', ...child};
      ctx.sidebarRight.openResource(planAddress({session, callId}));
    },
  });
  const reviewWindow = randomUUID();
  const reviewStore = createPlanReviewStore();
  ctx.slots.inject('conversation.chat.turnTail', () => ctx.slots.register({
    name:'conversation.chat.turnTail', id:previewId, locale:NS,
    inject:(sessionId) => {
      const binding = ctx.sessions.binding(sessionId);
      if (binding === undefined) throw new Error(`ui-plan: unknown session "${sessionId}"`);
      const chat = ctx.uiConversation.binding(binding).target('chat');
      return {
        ...open(sessionId),
        keyedHooks:{
          plans:(turn) => {
            const snapshot = chat.getSnapshot();
            if (snapshot === undefined) throw new Error('ui-plan: Chat target is unavailable');
            return snapshot.nodes.turnDataSource(Number(turn), 'submitted-plan');
          },
        },
      };
    },
  }, PlanCards));
  ctx.slots.inject('conversation.plan-review.actions', () => ctx.slots.register({
    name:'conversation.plan-review.actions', id:previewId, locale:NS, store:reviewStore,
    inject:(sessionId) => ({
      openReview:(review, requestKey) => {
        if (review.callId !== undefined) { open(sessionId).openPlan(review.callId); return; }
        ctx.sidebarRight.openResource(reviewPreviewAddress(sessionId, `${reviewWindow}:${requestKey}`), {
          params:{planReview:{markdown:review.plan, title:extractMarkdownPlainText(review.plan, {mode:'first-line'})}},
        });
      },
      hooks:{sidebarMounted:ctx.sidebarRight.mounted},
    }),
  }, PlanReviewOpen));
  ctx.slots.inject('sidebar.right.pane.tab', () => ctx.slots.register({
    name:'sidebar.right.pane.tab', key:previewId, locale:NS,
  }, PlanPreview));
  ctx.slots.inject('sidebar.right.pane.tab.title', () => ctx.slots.register({
    name:'sidebar.right.pane.tab.title', key:previewId,
  }, PlanTitle));

  ctx.slots.inject('conversation.input.plan', () => ctx.slots.register({
    name:'conversation.input.plan',
    locale:NS,
    inject:(sessionId) => ({
      // Failure strings stay English (error-surface policy: not localized).
      exitPlanMode:async () => {
        const result = await ctx.remote.commands.execute(sessionId, '/plan off', []);
        if (!result.ok) return `${result.error.message} (${result.error.code})`;
        if (result.value === undefined) return 'unknown command: /plan off';
        return null;
      },
    }),
  }, PlanChip));
}
