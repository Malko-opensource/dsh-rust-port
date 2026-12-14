import { type InspectorSourceGeneration, type InspectorSourceId } from "../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/ids.js";
import { type InspectorJsonValue } from "../../../../../../../../client-modules/packages/experimental/inspector/src/shared/json.js";
import { INSPECTOR_PROTOCOL_VERSION } from "../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/version.js";
import { type ClientConsoleCapability, type ClientConsoleDisableFrame, type ClientConsoleEnableFrame, type ClientConsoleEventFrame, type ClientRuntimeCapability, type ClientRuntimeCancelFrame, type ClientRuntimeRequestFrame, type ClientRuntimeResponseAcknowledgedFrame, type ClientRuntimeResponseFrame, type ClientRuntimeSessionClosedFrame } from "./runtime/index.js";
import { type ClientSourceRequestFrame, type ClientSourceResponseFrame, type ClientSourceSessionClosedFrame, type ClientSourcesCapability } from "./sources/index.js";
export { INSPECTOR_PROTOCOL_VERSION } from "../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/version.js";
export type InspectorSourceKind = 'host' | 'client';
export type InspectorSourceCapability = ClientRuntimeCapability | ClientConsoleCapability | ClientSourcesCapability;
export interface InspectorSourceDescriptor {
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly kind: InspectorSourceKind;
    readonly label: string;
    readonly timeOriginMs: number;
    readonly capabilities: readonly InspectorSourceCapability[];
}
export interface InspectorRecordInput {
    readonly monotonicMs: number;
    readonly topic: string;
    readonly payload: InspectorJsonValue;
}
export interface SourceOpenFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'source/open';
    readonly source: InspectorSourceDescriptor;
    readonly topics: readonly string[];
}
export interface SourceReplaceFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'source/replace';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly nextSequence: number;
    readonly records: readonly InspectorRecordInput[];
}
export interface SourceAppendFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'source/append';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly firstSequence: number;
    readonly droppedBefore: number;
    readonly records: readonly InspectorRecordInput[];
}
export interface SourceCloseFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'source/close';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
}
export type SourceToWorkerFrame = SourceOpenFrame | SourceReplaceFrame | SourceAppendFrame | SourceCloseFrame | ClientConsoleEventFrame | ClientRuntimeResponseFrame | ClientSourceResponseFrame;
export interface SourceAcceptedFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'source/accepted';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
}
export interface SourceAppendAcknowledgedFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'source/append-acknowledged';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly nextSequence: number;
}
export interface SourceResnapshotFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'source/resnapshot';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly expectedSequence: number;
    readonly reason: string;
}
export interface SourceRejectedFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'source/rejected';
    readonly code: 'invalid-frame' | 'version-mismatch' | 'unauthorized';
    readonly message: string;
}
export type WorkerToSourceFrame = SourceAcceptedFrame | SourceAppendAcknowledgedFrame | SourceResnapshotFrame | SourceRejectedFrame | ClientConsoleEnableFrame | ClientConsoleDisableFrame | ClientRuntimeCancelFrame | ClientRuntimeRequestFrame | ClientRuntimeResponseAcknowledgedFrame | ClientRuntimeSessionClosedFrame | ClientSourceRequestFrame | ClientSourceSessionClosedFrame;
export declare function parseWorkerSourceFrame(value: unknown): WorkerToSourceFrame;
export declare function parseSourceFrame(value: unknown, maxRecords: number): SourceToWorkerFrame;
