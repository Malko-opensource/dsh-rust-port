import type { ImageAttachmentRef } from "../../../../../../gateway/declarations/packages/attachment/attachment/src/index.js";
import type { ConversationLocation, ConversationViewNode } from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
export type LoadOlderResult = 'prepared' | 'exhausted' | 'retry';
export interface StatsUsage {
    readonly inputTokens?: number;
    readonly outputTokens?: number;
    readonly cacheReadTokens?: number;
    readonly cacheWriteTokens?: number;
}
export interface StatsCall {
    readonly callId: string;
    readonly seq: number;
    readonly name: string | null;
    readonly hint: string | null;
    readonly chars: number | null;
    readonly lines: number | null;
    readonly error: boolean;
    readonly added: number | null;
    readonly removed: number | null;
    readonly before: string | null;
    readonly after: string | null;
    readonly args: string | null;
    readonly inner: boolean;
    readonly text: string | null;
    readonly truncated: boolean;
    readonly ms: number | null;
    readonly startedAt: number | null;
    readonly endedAt: number | null;
}
export interface StatsToolCount {
    readonly name: string;
    readonly count: number;
}
export interface StatsStepState {
    readonly turn: number;
    readonly step: number;
    readonly startSeq: number | null;
    readonly startTime: number | null;
    readonly endTime: number | null;
    readonly ended: boolean;
    readonly firstTokenTime: number | null;
    readonly messageTime: number | null;
    readonly usage: StatsUsage | null;
    readonly interrupted: boolean;
    readonly toolPairs: number;
    readonly toolMs: number;
    readonly toolOpen: number;
    readonly toolMissing: number;
    readonly pending: Map<string, number>;
    readonly tools: Map<string, number>;
    readonly calls: Map<string, StatsCall>;
    readonly starts: Map<string, number>;
    readonly retries: number;
    readonly toolErrors: number;
    readonly mark: 'prompt' | 'end' | null;
    readonly prompt: string | null;
    readonly images: readonly ImageAttachmentRef[];
    readonly closed: boolean;
    readonly closeKind: string | null;
    readonly trigger: string | null;
    readonly triggerSender: string | null;
    readonly answer: string | null;
    readonly answerBody: string | null;
    readonly answerTruncated: boolean;
}
export interface StatsStepMetrics {
    readonly turn: number;
    readonly step: number;
    readonly startTime: number | null;
    readonly endTime: number | null;
    readonly context: number | null;
    readonly ttft: number | null;
    readonly model: number | null;
    readonly decode: number | null;
    readonly tps: number | null;
    readonly output: number | null;
    readonly tool: number | null;
    readonly toolWall: number | null;
    readonly tools: readonly StatsToolCount[];
    readonly calls: readonly StatsCall[];
    readonly toolOutput: number | null;
    readonly retries: number;
    readonly toolErrors: number;
    readonly answer: string | null;
    readonly answerBody: string | null;
    readonly answerTruncated: boolean;
    readonly cacheRead: number | null;
    readonly cacheWrite: number | null;
    readonly cacheHit: number | null;
    readonly wall: number | null;
    readonly toolPending: number;
    readonly running: boolean;
    readonly interrupted: boolean;
    readonly aborted: boolean;
    readonly ttftPending?: number;
    readonly mark?: 'prompt' | 'end' | null;
    readonly prompt?: string | null;
    readonly images?: readonly ImageAttachmentRef[];
    readonly closed?: boolean;
    readonly closeKind?: string | null;
}
export interface StatsTurnMetrics {
    readonly turn: number;
    readonly steps: readonly StatsStepMetrics[];
    readonly startTime: number | null;
    readonly context: number | null;
    readonly ttft: number | null;
    readonly ttftPending: number;
    readonly model: number | null;
    readonly modelPending: number;
    readonly decode: number | null;
    readonly tps: number | null;
    readonly output: number | null;
    readonly tool: number | null;
    readonly toolWall: number | null;
    readonly toolPending: number;
    readonly tools: readonly StatsToolCount[];
    readonly cacheHit: number | null;
    readonly cacheRead: number | null;
    readonly cacheWrite: number | null;
    readonly cacheContext: number | null;
    readonly retries: number;
    readonly toolErrors: number;
    readonly toolOutput: number;
    readonly lastStepWall: number | null;
    readonly running: boolean;
    readonly interrupted: boolean;
    readonly aborted: boolean;
    readonly wall: number | null;
    readonly compactions: readonly StatsCompactionMetrics[];
    readonly events: readonly StatsEventMetrics[];
    readonly prompt: string | null;
    readonly promptImages: readonly ImageAttachmentRef[];
    readonly promptSource: string | null;
    readonly promptSender: string | null;
    readonly answer: string | null;
}
export type StatsEventKind = 'request-header' | 'system-prompt' | 'tool-set' | 'context-prune' | 'request-context' | 'model-retry' | 'model-attempt' | 'context-refresh' | 'approval';
export interface StatsEventMetrics {
    readonly kind: StatsEventKind;
    readonly turn: number | null;
    readonly step: number | null;
    readonly time: number;
    readonly reason: string | null;
    readonly series: boolean;
    readonly provider: string | null;
    readonly model: string | null;
    readonly toolCount: number | null;
    readonly surfaceOp: 'append' | 'replace' | 'clear' | null;
    readonly chars: number | null;
    readonly added: readonly string[];
    readonly removed: readonly string[];
    readonly shadowedTokens: number | null;
    readonly status: string | null;
    readonly retry: number | null;
    readonly delayMs: number | null;
    readonly error: string | null;
    readonly label: string | null;
}
export interface StatsCompactionMetrics {
    readonly compactionId: string;
    readonly turn: number | null;
    readonly startTime: number;
    readonly endTime: number | null;
    readonly wall: number | null;
    readonly running: boolean;
    readonly context: number | null;
    readonly output: number | null;
    readonly cacheHit: number | null;
    readonly cacheRead: number | null;
    readonly cacheWrite: number | null;
    readonly provider: string | null;
    readonly model: string | null;
    readonly shadowedTokens: number | null;
    readonly summaryChars: number | null;
    readonly error: string | null;
}
export interface StatsCompactionState {
    readonly compactionId: string;
    readonly turn: number | null;
    readonly startSeq: number;
    readonly startTime: number;
    readonly summarySeq: number | null;
    readonly endSeq: number | null;
    readonly endTime: number | null;
    readonly error: string | null;
    readonly provider: string | null;
    readonly model: string | null;
    readonly usage: StatsUsage | null;
    readonly shadowedTokens: number | null;
    readonly summaryChars: number | null;
    readonly checkpointSeq: number | null;
}
export type StatsContribution = {
    readonly kind: 'step';
    readonly metrics: StatsStepMetrics;
} | {
    readonly kind: 'inner';
    readonly turn: number;
    readonly step: number;
    readonly calls: readonly StatsCall[];
} | {
    readonly kind: 'prompt';
    readonly turn: number;
    readonly prompt: string | null;
    readonly images: readonly ImageAttachmentRef[];
    readonly source: string;
    readonly sender: string | null;
} | {
    readonly kind: 'compaction';
    readonly metrics: StatsCompactionMetrics;
} | {
    readonly kind: 'event';
    readonly metrics: StatsEventMetrics;
} | {
    readonly kind: 'end';
    readonly turn: number;
    readonly closeKind: string | null;
    readonly endTime: number | null;
};
export interface StatsViewNode extends ConversationViewNode {
    readonly anchorSeq: number;
    readonly location: ConversationLocation;
    readonly data: StatsContribution;
}
export interface StatsSnapshot {
    readonly turns: readonly StatsTurnMetrics[];
    readonly stepCount: number;
}
declare module "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface ConversationViewSnapshotMap {
        stats: StatsSnapshot;
    }
}
