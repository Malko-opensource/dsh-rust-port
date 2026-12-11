import type { FileAttachmentRef } from "../../../../../../../gateway/declarations/packages/attachment/attachment/src/index.js";
import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SubagentAddress } from "../../../../../../../gateway/declarations/packages/subagent/subagent/src/client.js";
import type { RemoteFailure } from "../../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { SessionRequestId } from "../../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
export interface PendingSubmissionImage {
    readonly previewUrl: string;
    readonly name?: string;
    readonly width?: number;
    readonly height?: number;
}
export interface PendingSubmissionImageAttachment {
    readonly type: 'image';
    readonly value: PendingSubmissionImage;
}
export interface PendingSubmissionFileAttachment {
    readonly type: 'file';
    readonly value: FileAttachmentRef;
}
export type PendingSubmissionAttachment = PendingSubmissionImageAttachment | PendingSubmissionFileAttachment;
export type PendingSubmissionPlacement = 'transcript' | 'queued' | 'steering';
export interface PendingSubmission {
    readonly requestId: SessionRequestId;
    readonly placement: PendingSubmissionPlacement;
    readonly time: number;
    readonly text: string;
    readonly attachments: readonly PendingSubmissionAttachment[];
}
export type OpenState = 'cold' | 'loading' | 'open' | 'error';
export interface PromptError {
    readonly op: 'send' | 'stop';
    readonly error: RemoteFailure;
}
export interface SessionSnapshot {
    readonly sessionId: SessionId;
    readonly pendingSubmissions: readonly PendingSubmission[];
    readonly running: boolean;
    readonly subagent: {
        readonly address: SubagentAddress;
    } | null;
    readonly removed: boolean;
    readonly openState: OpenState;
    readonly openError: RemoteFailure | null;
    readonly hasMore: boolean;
    readonly historyWasPartial: boolean;
    readonly loadingOlder: boolean;
    readonly historyLoadStatus: 'idle' | 'loading' | 'pendingConsumption' | 'error';
    readonly promptError: PromptError | null;
    readonly blank: boolean;
    readonly lastAgentError: string | null;
    readonly promptAttempted: boolean;
    readonly awaitingFirstTurn: boolean;
}
