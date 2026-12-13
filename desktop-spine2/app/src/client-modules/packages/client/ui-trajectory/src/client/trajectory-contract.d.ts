/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../gateway/declarations/vendor/cordis/src/events.js";
import type { AssistantMessageNode, AssistantTiming, ConversationNode, PartialAssistant, RunningToolCall, ToolCallBlock } from "../../../ui-conversation/src/client/contract/records.js";
import type { ConversationLocation, ConversationViewNode } from "../../../ui-conversation/src/client/contract/conversation.js";
import type { ConversationPromptSnapshot, RequestPromptChange, RequestView, SystemPromptNode } from "../../../ui-conversation/src/client/contract/request-inspection.js";
import type { MessageImagesOwnerProps } from "../../../ui-conversation/src/client/contract/slots.js";
import type { SnapshotSelectorHook } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
export interface TrajectoryRequestHeaderState {
    readonly seq: number;
    readonly time: number;
    readonly prompt: ConversationPromptSnapshot;
    readonly change?: RequestPromptChange;
    readonly location: ConversationLocation;
}
export interface TrajectoryPartialAssistant extends PartialAssistant {
    readonly timing?: Pick<AssistantTiming, 'stepStartTime' | 'firstTokenTime'>;
}
export type TrajectoryContribution = {
    readonly kind: 'system-prompt';
    readonly prompt: SystemPromptNode;
} | {
    readonly kind: 'node';
    readonly node: ConversationNode;
} | {
    readonly kind: 'assistant';
    readonly node?: AssistantMessageNode;
    readonly partial: TrajectoryPartialAssistant | null;
    readonly request?: Extract<RequestView, {
        purpose: 'assistant';
    }>;
} | {
    readonly kind: 'tool';
    readonly root: ToolCallBlock;
} | {
    readonly kind: 'request-header';
    readonly header: TrajectoryRequestHeaderState;
} | {
    readonly kind: 'compaction';
    readonly request: Extract<RequestView, {
        purpose: 'compaction';
    }>;
} | {
    readonly kind: 'session-end';
    readonly seq: number;
    readonly time: number;
} | {
    readonly kind: 'turn-end';
    readonly turn: number;
    readonly time: number;
    readonly error?: string;
    readonly errorCode?: string;
};
export interface TrajectoryConversationViewNode extends ConversationViewNode {
    readonly target: 'trajectory';
    readonly anchorSeq: number;
    readonly location: ConversationLocation;
    readonly data: TrajectoryContribution;
}
export interface TrajectorySnapshot {
    readonly systemPrompts?: readonly SystemPromptNode[];
    readonly eventNodes: readonly ConversationNode[];
    readonly eventLocations: ReadonlyMap<number, ConversationLocation>;
    readonly requests: readonly RequestView[];
    readonly callSchemas: ReadonlyMap<string, ConversationPromptSnapshot['tools'][number]>;
    readonly partial: TrajectoryPartialAssistant | null;
    readonly runningCalls: readonly RunningToolCall[];
}
export type UseTrajectory = SnapshotSelectorHook<TrajectorySnapshot>;
declare module "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface ConversationViewSnapshotMap {
        trajectory: TrajectorySnapshot;
    }
}
declare module "../../../ui-slots/src/client/index.js" {
    interface SessionStandardProps {
        useTrajectory: UseTrajectory;
    }
    interface SlotMap {
        'conversation.trajectory.images': {
            kind: 'single';
            scope: 'session';
            owner: MessageImagesOwnerProps;
        };
    }
}
