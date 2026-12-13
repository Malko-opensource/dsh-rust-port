import type {} from "../../../../../../../client-types/packages/compaction/compaction/src/types.js";
import type {} from "../../../../../../../gateway/declarations/packages/interaction/commands/src/types.js";
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { CommandNode, CompactionSummaryNode, ConversationMatch, ConversationNodeDefinition } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { ManualCompactionChatData } from "../contract/chat-nodes.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        command: CommandNode;
        'manual-compaction': ManualCompactionChatData;
    }
}
type CommandId = CommandNode['commandId'];
interface CommandState {
    readonly command: CommandNode;
    readonly summary?: ConversationMatch;
    readonly checkpoint?: ConversationMatch;
}
interface CompactionEvidence {
    readonly summary?: ConversationMatch;
    readonly checkpoint?: ConversationMatch;
}
declare function compactSource(event: Parameters<ConversationNodeDefinition['match']>[0]): {
    compactionId: string;
    sourceCommandId?: CommandId;
} | undefined;
declare function compactSummary(match: ConversationMatch | undefined, checkpoint: ConversationMatch): CompactionSummaryNode;
export declare function updateCompactionState<State extends CompactionEvidence>(state: State, match: ConversationMatch): State;
export declare const commandDefinition: ConversationNodeDefinition<CommandState>;
export declare function registerCommandConversationNode(ctx: Context): void;
export { compactSource, compactSummary };
