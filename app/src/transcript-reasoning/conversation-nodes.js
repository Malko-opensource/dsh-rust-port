// Port of packages/client/ui-chat/src/client/conversation-nodes/register.ts @841f76d (registerConversationNodes,
// :22-40): the Chat business Definitions, the Chat target builder and the process group rule, registered on the
// public `uiConversation` service so every reader of `binding(session).target('chat')` (Session Inspector's Chat
// rows, chat-node/model.js:79) sees the same Chat target. The product keeps the message and turn-tail Definitions
// in transcript-triggers/message.js and transcript-feedback/turn-tail.js; the others are the client-modules ports.
import {registerAssistantConversationNode} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/assistant.js';
import {registerCommandConversationNode} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/command.js';
import {registerCompactionConversationNode} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/compaction.js';
import {registerUnknownConversationFallback} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/fallback.js';
import {registerInboxConversationNodes} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/inbox.js';
import {registerInheritedHistoryConversationNode} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/inherited-history.js';
import {registerRequestPromptConversationNode} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/request-prompt.js';
import {registerRetryConversationNode} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/retry.js';
import {registerToolConversationNode} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/tool.js';
import {registerTurnErrorConversationNode} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/turn-error.js';
import {registerTurnMaxTokensConversationNode} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/turn-max-tokens.js';
import {registerTurnProcess} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/turn-process.js';
import {processGroupDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/process-groups.js';
import {registerMessageConversationNode} from '../transcript-triggers/message.js';
import {registerTurnTailConversationNode} from '../transcript-feedback/turn-tail.js';
import {registerChatConversationView} from './chat-snapshot-builder.js';

/**
 * Register the Chat business Definitions and target builder contributed by this package.
 * @param ctx - owning UI Conversation context.
 */
export function registerConversationNodes(ctx) {
  registerInboxConversationNodes(ctx);
  registerMessageConversationNode(ctx);
  registerRequestPromptConversationNode(ctx);
  registerAssistantConversationNode(ctx);
  registerTurnProcess(ctx);
  registerToolConversationNode(ctx);
  registerCommandConversationNode(ctx);
  registerCompactionConversationNode(ctx);
  registerInheritedHistoryConversationNode(ctx);
  registerRetryConversationNode(ctx);
  registerTurnErrorConversationNode(ctx);
  registerTurnMaxTokensConversationNode(ctx);
  registerTurnTailConversationNode(ctx);
  registerUnknownConversationFallback(ctx);
  registerChatConversationView(ctx);
  ctx.uiConversation.groups.register(processGroupDefinition);
}
