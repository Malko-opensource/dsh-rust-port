import type { ClientConsoleDisableFrame, ClientConsoleEnableFrame, ClientRuntimeCancelFrame, ClientRuntimeRequestFrame, ClientRuntimeResponseAcknowledgedFrame, ClientRuntimeSessionClosedFrame } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/runtime/index.js";
import type { ClientSourceRequestFrame, ClientSourceSessionClosedFrame } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/sources/index.js";
import type { SourceAcceptedFrame, SourceAppendAcknowledgedFrame, SourceRejectedFrame, SourceResnapshotFrame, WorkerToSourceFrame } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/observation.js";
export interface ClientBridgeFrameHandlers {
    accepted(frame: SourceAcceptedFrame): void;
    acknowledged(frame: SourceAppendAcknowledgedFrame): void;
    resnapshot(frame: SourceResnapshotFrame): void;
    rejected(frame: SourceRejectedFrame): void;
    runtime(frame: ClientRuntimeRequestFrame): void;
    runtimeCanceled(frame: ClientRuntimeCancelFrame): void;
    runtimeAcknowledged(frame: ClientRuntimeResponseAcknowledgedFrame): void;
    runtimeClosed(frame: ClientRuntimeSessionClosedFrame): void;
    consoleEnabled(frame: ClientConsoleEnableFrame): void;
    consoleDisabled(frame: ClientConsoleDisableFrame): void;
    sources(frame: ClientSourceRequestFrame): void;
    sourcesClosed(frame: ClientSourceSessionClosedFrame): void;
}
export declare function dispatchBridgeFrame(frame: WorkerToSourceFrame, handlers: ClientBridgeFrameHandlers): void;
