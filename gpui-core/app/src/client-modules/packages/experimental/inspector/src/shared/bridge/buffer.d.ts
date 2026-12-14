import type { InspectorSourceGeneration, InspectorSourceId } from "./ids.js";
import { type InspectorJsonValue } from "../json.js";
import type { SourceAppendFrame, SourceReplaceFrame } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/observation.js";
export declare function maxStatePayloadBytes(maxFrameBytes: number): number;
export interface InspectorSourceBufferOptions {
    readonly topics: readonly string[];
    readonly maxQueuedRecords: number;
    readonly maxQueuedBytes: number;
    readonly maxRecordsPerFrame: number;
    readonly maxFrameBytes: number;
}
export declare class InspectorSourceBuffer {
    private readonly options;
    private readonly queue;
    private readonly state;
    private queuedBytes;
    private nextSequence;
    private expectedSequence;
    constructor(options: InspectorSourceBufferOptions);
    get hasPending(): boolean;
    publish(topic: string, payload: InspectorJsonValue, monotonicMs: number): void;
    setState(topic: string, payload: InspectorJsonValue, monotonicMs: number): void;
    replacement(sourceId: InspectorSourceId, generation: InspectorSourceGeneration): SourceReplaceFrame;
    takeBatch(sourceId: InspectorSourceId, generation: InspectorSourceGeneration): SourceAppendFrame | undefined;
    discardPending(): void;
    private record;
    private enqueue;
    private stateFits;
}
