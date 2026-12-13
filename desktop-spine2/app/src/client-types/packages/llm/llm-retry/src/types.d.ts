import type { LlmFailure } from "../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { RetryId } from "./brand.js";
export type { RetryId };
declare module "../../../../../gateway/declarations/packages/core/session/src/types.js" {
    interface SessionEventMap {
        'llm/retry': LlmRetryEventData;
        'llm/retry-started': LlmRetryStartedEventData;
    }
}
export type LlmRetryEventData = {
    retryId: RetryId;
    turn: number;
    step: number;
    provider: string;
    mode: 'normal';
    policyKey: string;
    retry: number;
    maxRetries: number;
    delayMs: number;
    failure: LlmFailure;
} | {
    retryId: RetryId;
    turn: number;
    step: number;
    provider: string;
    mode: 'always';
    policyKey: string;
    retry: number;
    delayMs: number;
    failure: LlmFailure;
};
export interface LlmRetryStartedEventData {
    retryId: RetryId;
    turn: number;
    step: number;
    retry: number;
}
