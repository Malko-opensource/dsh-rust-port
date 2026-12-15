// Port of the reasoning and turn-tail hosts of packages/client/ui-chat/src/client (apply.ts:255-262 'conversation.view'
// chat entry; chat/register-node-renderers.ts:30-45 reasoning Factory and default body, :58-72 'assistant-step' node,
// :92-101 'turn-tail' node). Package '@deepseek-ai/dsh-client-ui-chat' (client entry).
//
// Differences from the original apply, all because the product has no Chat projection yet:
// - The chat view entry declares 'conversation.chat.node' directly instead of through 'conversation.chat.flow'
//   (ChatFlow and its grouping are not ported); its body is the product transcript (SessionTranscript), which
//   renders its assistant rows through the 'assistant-step' node and each completed Turn through the 'turn-tail'
//   node. The view's store, interactions, openFile and file-path services are not supplied.
// - 'assistant-step' renders the transcript's existing block markup and hosts 'conversation.chat.reasoning.body'
//   through ReasoningRow and 'conversation.chat.message.images' for each consecutive image group ({images, loadImage,
//   align:'start'}, AssistantMarkdown.tsx:115-131; the gallery is the ui-attachment occupant). Node occupants receive `node`, `useTurnData` and `useDisclosure` as owner props
//   (the original binds them through CHAT_NODE_INJECT, apply.ts:70-78); the disclosure has no Turn reset source.
//   `presentation` is the fixed Detailed policy (the product has no transcript-view setting service);
//   `performanceUsage` is the fixed default ('detailed') and TurnUsagePanel is not ported, so no usage panel.
// - The 'turn-tail' node passes the Session binding's `useAccess` and an owner `forkAt` to the branch action; the
//   product transcript supplies no `forkAt` (no fork service), so the branch stays absent there.
// - Only the 'assistant-step' and 'turn-tail' node keys are registered; other node kinds stay with the transcript.
// - The Chat business Definitions and target (conversation-nodes.js) register on `uiConversation` when that service
//   is installed (the original injects it unconditionally, apply.ts:82).
import ReasoningContent from './ReasoningContent.svelte';
import DefaultReasoningBody from './DefaultReasoningBody.svelte';
import ChatView from './ChatView.svelte';
import AssistantStepNode from './AssistantStepNode.svelte';
import TurnTailNode from './TurnTailNode.svelte';
import {zh, en, ja, es, fr, de, ru, pt} from '../ported/packages/client/ui-chat/src/client/locale.ts';
import {presentationPolicyFor} from '../client-modules/packages/client/ui-chat/src/client/presentation-policy.js';
import {registerConversationNodes} from './conversation-nodes.js';
import {registerFenceLayers} from './fence-layers.js';
import {DEFAULT_PERFORMANCE_USAGE, DEFAULT_TRANSCRIPT_VIEW_MODE} from '../client-modules/packages/client/ui-chat/src/chat-settings.js';

export const name = '@deepseek-ai/dsh-client-ui-chat';
/** Services this half reads: the Slot registry and the locale face. */
export const inject = ['slots', 'locale'];

/** Dictionary namespace owned by ui-chat (locale.ts NS). */
export const NS = 'chat';

const constant = value => ({getSnapshot:() => value, subscribe:() => () => {}});

/**
 * Register the Chat view, the reasoning Factory with its default body, and the assistant-step / turn-tail nodes.
 * @param ctx - client root context.
 */
export function apply(ctx) {
  const {slots, locale} = ctx;
  ctx.effect(() => locale.register(NS, {zh, en, ja, es, fr, de, ru, pt}), 'ui-chat: locale');
  const t = locale.bind(NS);
  const presentation = constant(presentationPolicyFor(DEFAULT_TRANSCRIPT_VIEW_MODE));
  const performanceUsage = constant(DEFAULT_PERFORMANCE_USAGE);
  ctx.effect(() => slots.registerFactory({
    name:'conversation.chat.reasoning.content',
    scope:'root',
    locale:NS,
  }, ReasoningContent), 'ui-chat: reasoning content');
  slots.inject('conversation.chat.reasoning.body', () => slots.register({
    name:'conversation.chat.reasoning.body',
    priority:100,
  }, DefaultReasoningBody));
  slots.inject('conversation.view', () => slots.register({
    name:'conversation.view',
    id:'chat',
    order:0,
    label:() => t('view.chat'),
    locale:NS,
    children:{
      'conversation.chat.node':{kind:'keyed', scope:'session'},
      // apply.ts:265: every Markdown fence in the Chat flow, keyed by its language word (FenceSlot.svelte).
      'conversation.chat.markdown.fence':{kind:'hoc', scope:'session'},
      // apply.ts:266: one Session-level occupant beside the transcript (ChatView.svelte's aside layer).
      'conversation.chat.aside':{kind:'single', scope:'session'},
    },
  }, ChatView));
  registerFenceLayers(ctx, NS);
  slots.inject('conversation.chat.node', () => slots.register({
    name:'conversation.chat.node',
    key:'assistant-step',
    locale:NS,
    children:{
      'conversation.chat.reasoning.body':{kind:'single', scope:'session'},
      'conversation.chat.message.images':{kind:'single', scope:'session'},
    },
    inject:() => ({hooks:{presentation}}),
  }, AssistantStepNode));
  slots.inject('conversation.chat.node', () => slots.register({
    name:'conversation.chat.node',
    key:'turn-tail',
    locale:NS,
    inject:() => ({hooks:{performanceUsage}}),
    children:{
      'conversation.chat.turnTail':{kind:'list', scope:'session'},
      'conversation.chat.assistant-actions':{kind:'list', scope:'session'},
    },
  }, TurnTailNode));
  // The Chat target on the public Conversation service (apply.ts:152 registerConversationNodes): Session Inspector and
  // every other `binding(session).target('chat')` reader assemble the same Chat Nodes as the transcript.
  ctx.inject(['uiConversation'], scope => registerConversationNodes(scope));
}
