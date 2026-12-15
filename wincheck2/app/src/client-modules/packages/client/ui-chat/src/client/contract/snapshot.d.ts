import type { ConversationNode, ConversationTimelineSnapshot, PartialAssistant, RunningToolCall } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { ChatConversationViewNode, ChatNodeDataMap, ChatNodeKind } from "./chat-nodes.js";
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { TurnProcessSpec } from "./turn-process.js";
export type { AssistantBlock, AssistantMessageNode, AssistantProviderMetadataView, AssistantRequestConfig, AssistantTiming, CommandNode, CompactionSummaryNode, ContextMessageNode, ConversationNode, ModelRetryNode, PartialAssistant, PreparingToolCall, RunningToolCall, StartedToolCall, SteeringMessageNode, TodoItem, ToolArgs, ToolCallBlock, ToolResultNode, TurnErrorNode, TurnMaxTokensNode, UnknownSurfaceNode, UserMessageNode, } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
export interface ChatNodeSource {
    readonly getSnapshot: () => ChatConversationViewNode | undefined;
    readonly subscribe: (listener: () => void) => () => void;
}
export interface ChatNodeProcessSource {
    readonly getSnapshot: () => ChatTurnProcessPresentation | undefined;
    readonly subscribe: (listener: () => void) => () => void;
}
export interface ChatNodeStore {
    get(key: string): ChatConversationViewNode | undefined;
    source(key: string): ChatNodeSource;
    bottomSource(key: string): ObservableSnapshot<boolean>;
    turnDataSource<Kind extends ChatNodeKind>(turn: number, kind: Kind): ObservableSnapshot<readonly ChatNodeDataMap[Kind][]>;
    processSource(key: string): ChatNodeProcessSource;
    values(): readonly ChatConversationViewNode[];
}
export interface TurnNavigationItem {
    readonly turn: number;
    readonly anchorKey: string;
    readonly prompt: string;
    readonly response: string;
}
export interface ChatTurnNavigationIndex {
    items(): readonly TurnNavigationItem[];
}
export interface ChatLocationNodeIndex {
    getTurn(turn: number): readonly string[];
    getStep(turn: number, step: number): readonly string[];
}
export interface ChatTurnProcessPresentation {
    readonly turn: number;
    readonly spec: TurnProcessSpec;
    readonly turnStarted: boolean;
    readonly turnClosed: boolean;
    readonly hasExternalProcess: boolean;
    readonly hasNonReplyProcess: boolean;
    readonly hasInterleavedInput: boolean;
}
export interface LegacyConversationSlice {
    readonly nodes: readonly ConversationNode[];
    readonly turnTimings: ReadonlyMap<number, {
        readonly startTime: number;
        readonly endTime?: number;
    }>;
    readonly turnEnds: ReadonlyMap<number, number>;
    readonly partial: PartialAssistant | null;
    readonly runningCalls: readonly RunningToolCall[];
}
export interface ChatSnapshot {
    readonly order: readonly string[];
    readonly nodes: ChatNodeStore;
    readonly locations: ChatLocationNodeIndex;
    readonly navigation: ChatTurnNavigationIndex;
    readonly timeline: ConversationTimelineSnapshot;
    readonly legacy: LegacyConversationSlice;
}
declare module "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface ConversationViewSnapshotMap {
        chat: ChatSnapshot;
    }
}
export declare const EMPTY_CHAT_SNAPSHOT: ChatSnapshot;
