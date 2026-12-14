import type {} from "../../../../../../../client-types/packages/compaction/compaction/src/types.js";
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { CompactionSummaryNode, ConversationMatch, ConversationNodeDefinition } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        compaction: CompactionSummaryNode | CompactionProgress;
    }
}
export type CompactionProgress = {
    readonly kind: 'compaction-progress';
} & ({
    readonly status: 'running';
} | {
    readonly status: 'interrupted';
} | {
    readonly status: 'ended';
    readonly error?: string;
});
interface CompactionState {
    readonly ended?: ConversationMatch;
    readonly summary?: ConversationMatch;
    readonly checkpoint?: ConversationMatch;
}
export declare const compactionDefinition: ConversationNodeDefinition<CompactionState>;
export declare function registerCompactionConversationNode(ctx: Context): void;
export {};
