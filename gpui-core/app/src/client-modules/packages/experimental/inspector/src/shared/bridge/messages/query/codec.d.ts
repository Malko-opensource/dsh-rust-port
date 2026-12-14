import type { InspectorQueryRequestFrame, InspectorQueryRequestId, InspectorQueryResponseFrame } from "../../../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/query/frames.js";
import type { InspectorSourceGeneration, InspectorSourceId } from "../../ids.js";
export interface InspectorQueryFrameIdentity {
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly requestId: InspectorQueryRequestId;
}
export declare function isInspectorQueryRequestEnvelope(value: unknown): boolean;
export declare function isInspectorQueryResponseEnvelope(value: unknown): boolean;
export declare function parseInspectorQueryRequestFrame(value: unknown): InspectorQueryRequestFrame;
export declare function parseInspectorQueryFrameIdentity(value: unknown): InspectorQueryFrameIdentity;
export declare function parseInspectorQueryResponseFrame(value: unknown): InspectorQueryResponseFrame;
