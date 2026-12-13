import type { MessageId } from "../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { SessionId } from "../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SynthesisFailureCode } from "../../text-to-speech/src/types.js";
declare module "../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'readAloud/message-not-found': {
            readonly reason: string;
        };
        'readAloud/stale-plan': {
            readonly reason: string;
        };
        'readAloud/synthesis-failed': {
            readonly reason: string;
            readonly code?: SynthesisFailureCode;
        };
    }
}
export interface ReadAloudStatus {
    readonly state: 'ready' | 'sign-in-required' | 'unavailable';
    readonly synthesis?: SynthesisFacts;
}
export interface SynthesisFacts {
    readonly voices: readonly string[];
    readonly voice: string;
    readonly sampleRate: number;
}
export interface VoiceSelection {
    readonly voice: string;
}
export interface SampleRequest {
    readonly voice: string;
    readonly language: string;
}
export interface ReadingTarget {
    readonly sessionId: SessionId;
    readonly messageId: MessageId;
}
export interface ReadingSegment {
    readonly start: number;
    readonly end: number;
}
export interface ReadingPlan {
    readonly seq: number;
    readonly segments: readonly ReadingSegment[];
    readonly dispatchBelowMs: number;
    readonly sampleRate: number;
    readonly voice: string;
}
export interface SegmentRequest extends ReadingTarget, ReadingSegment {
    readonly seq: number;
    readonly voice: string;
}
export interface AudioFrame {
    readonly pcm: string;
}
