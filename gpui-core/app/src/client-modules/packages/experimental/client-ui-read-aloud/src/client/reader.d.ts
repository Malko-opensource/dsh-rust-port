import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { AudioFrame, ReadingPlan, ReadingTarget, SampleRequest, SegmentRequest } from "../../../../../../gateway/declarations/packages/experimental/read-aloud/src/types.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SynthesisFailureCode } from "../../../../../../gateway/declarations/packages/experimental/text-to-speech/src/types.js";
export type ReadingNotice = 'no-text' | 'failed' | SynthesisFailureCode;
export interface SampleTarget extends SampleRequest {
    readonly sampleRate: number;
}
export interface ReaderState {
    readonly reading: (ReadingTarget & {
        readonly phase: 'loading' | 'playing';
    }) | null;
    readonly notice: (ReadingTarget & {
        readonly seq: number;
        readonly kind: ReadingNotice;
    }) | null;
    readonly sample: {
        readonly voice: string;
        readonly phase: 'loading' | 'playing';
    } | null;
    readonly sampleNotice: {
        readonly seq: number;
        readonly kind: ReadingNotice;
    } | null;
}
export interface PcmPlayer {
    enqueue(pcm: Uint8Array, sampleRate: number): void;
    bufferedSeconds(): number;
    close(): void;
}
export interface ReaderPorts {
    plan(target: ReadingTarget, signal: AbortSignal): Promise<ReadingPlan>;
    synthesize(request: SegmentRequest, signal: AbortSignal): AsyncIterable<AudioFrame>;
    sample(request: SampleRequest, signal: AbortSignal): AsyncIterable<AudioFrame>;
    createPlayer(): PcmPlayer;
}
export declare class Reader {
    private readonly ports;
    readonly state: SnapshotStore<ReaderState>;
    private current;
    private kept;
    private notices;
    constructor(ports: ReaderPorts);
    toggle(target: ReadingTarget): void;
    toggleSample(sample: SampleTarget): void;
    stopSample(): void;
    leave(sessionId: SessionId): void;
    dismissNotice(seq: number): void;
    dismissSampleNotice(seq: number): void;
    dispose(): void;
    private begin;
    private stop;
    private release;
    private finish;
    private read;
    private audition;
    private receive;
    private end;
    private playedDownTo;
    private audible;
    private phase;
}
