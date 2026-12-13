import { type ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/index.ts";
import type { LlmAttemptId, StreamChunk } from "../../../../../../../gateway/declarations/packages/llm/llm/src/index.js";
import type { SessionEvent } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
export interface AssistantLiveChunkEvent {
    readonly type: 'assistant/live-chunk';
    readonly seq: number;
    readonly time: number;
    readonly data: {
        readonly attemptId: LlmAttemptId;
        readonly turn: number;
        readonly step: number;
        readonly chunk: StreamChunk;
    };
}
export type SessionEventLike = SessionEvent | AssistantLiveChunkEvent;
export type SessionEventLikeEntry = {
    readonly type: 'event';
    readonly event: SessionEvent;
} | {
    readonly type: 'transient';
    readonly event: AssistantLiveChunkEvent;
};
export type SessionLiveEventEntry = Extract<SessionEventLikeEntry, {
    readonly type: 'event';
}>;
export interface SessionAssistantSettlementEntry {
    readonly type: 'event';
    readonly event: SessionEvent<'assistant/message'> | SessionEvent<'assistant/attempt'>;
}
export type SessionTransientEventEntry = Extract<SessionEventLikeEntry, {
    readonly type: 'transient';
}>;
export type SessionEventChange = {
    readonly kind: 'replace';
    readonly entries: readonly SessionEventLikeEntry[];
} | {
    readonly kind: 'prepend';
    readonly entries: readonly SessionEventLikeEntry[];
} | {
    readonly kind: 'append';
    readonly entries: readonly SessionEventLikeEntry[];
} | {
    readonly kind: 'settle-assistant';
    readonly attemptId: LlmAttemptId;
    readonly entry?: SessionAssistantSettlementEntry;
};
export interface SessionEventWindow {
    readonly entries: readonly SessionEventLikeEntry[];
    readonly hasMore: boolean;
    readonly revision: number;
    readonly change: SessionEventChange;
}
export type SessionEventSource = ObservableSnapshot<SessionEventWindow>;
export declare class MutableSessionEventSource implements SessionEventSource {
    private readonly listeners;
    private window;
    private snapshot;
    getSnapshot(): SessionEventWindow;
    subscribe(listener: () => void): () => void;
    replace(entries: readonly SessionEventLikeEntry[], hasMore: boolean): void;
    prepend(entries: readonly SessionEventLikeEntry[], hasMore: boolean): void;
    append(entry: SessionEventLikeEntry): void;
    settleAssistant(attemptId: LlmAttemptId, entry?: SessionAssistantSettlementEntry): void;
    private publish;
}
