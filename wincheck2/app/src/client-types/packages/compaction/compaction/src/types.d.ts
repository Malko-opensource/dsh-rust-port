import type { ContentBlock, TokenUsage } from "../../../../../gateway/declarations/packages/llm/llm/src/index.js";
import type { CommandId } from "../../../../../gateway/declarations/packages/interaction/commands/src/types.js";
import type { SessionSeq } from "../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { CompactionId } from "./brand.js";
export type { CompactionId };
declare module "../../../../../gateway/declarations/packages/core/session/src/types.js" {
    interface SessionEventMap {
        'compaction/start': {
            compactionId: CompactionId;
            sourceCommandId?: CommandId;
            turn: number | null;
        };
        'compaction/summary': {
            compactionId: CompactionId;
            sourceCommandId?: CommandId;
            summary: ContentBlock[];
            shadowedRange: {
                start: SessionSeq;
                end: SessionSeq;
            };
            shadowedSeqs: SessionSeq[];
            shadowedTokenCount: number;
            provider: string;
            model: string;
            maxTokens?: number;
            usage?: TokenUsage;
        } & ({
            rawOutput: ContentBlock[];
            llmStreamCall: true;
        } | {
            rawOutput?: ContentBlock[];
            llmStreamCall?: never;
        });
        'compaction/end': {
            compactionId: CompactionId;
            sourceCommandId?: CommandId;
            turn: number | null;
            error?: string;
        };
        'compaction/prune': {
            shadowedRange: {
                start: SessionSeq;
                end: SessionSeq;
            };
            shadowedSeqs: SessionSeq[];
            shadowedTokenCount: number;
        };
    }
}
export interface CompactionResult {
    compactionId: CompactionId;
    sourceCommandId?: CommandId;
    startSeq: SessionSeq;
    summarySeq: SessionSeq;
    endSeq: SessionSeq;
    summary: ContentBlock[];
    shadowedRange: {
        start: SessionSeq;
        end: SessionSeq;
    };
    shadowedSeqs: SessionSeq[];
    shadowedTokenCount: number;
}
