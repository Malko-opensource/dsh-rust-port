import type {} from "../../../../../../../client-types/packages/core/tool-registry-ptc/src/types.js";
export {};
import type { SessionEvent } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ConversationNode, RunningToolCall } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
export declare const MAX_TOOL_CALL_TREE_DEPTH = 256;
export declare class ToolCallTree {
    private readonly childrenByParent;
    private readonly depthByCall;
    private readonly projectedByCall;
    private revision;
    private nodesCache;
    private runningCache;
    reset(): void;
    apply(event: SessionEvent): boolean;
    projectNodes(nodes: readonly ConversationNode[]): readonly ConversationNode[];
    projectRunningCalls(calls: readonly RunningToolCall[]): readonly RunningToolCall[];
    private projectBlock;
    private acceptEdge;
    private wouldCreateCycle;
}
