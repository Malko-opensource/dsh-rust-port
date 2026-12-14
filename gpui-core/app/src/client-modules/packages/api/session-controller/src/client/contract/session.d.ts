import type { FileAttachmentRef, ImageAttachmentRef } from "../../../../../../../gateway/declarations/packages/attachment/attachment/src/index.js";
import type { MessageId } from "../../../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { SessionId, SessionSeq } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { RemoteResult } from "../../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/index.ts";
import type { PromptContentPart, QueueAction, SessionRequestId } from "../../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
import type { PendingSubmissionAttachment, SessionSnapshot } from "./snapshot.js";
export type PendingSubmissionRetirement = {
    readonly reason: 'observed';
    readonly attachments: readonly (ImageAttachmentRef | FileAttachmentRef)[];
} | {
    readonly reason: 'failed';
};
export interface BeginSubmissionInput {
    readonly mode: 'queue' | 'steer';
    readonly text: string;
    readonly attachments: readonly PendingSubmissionAttachment[];
    readonly onAccept?: () => void;
    readonly onRetire?: (retirement: PendingSubmissionRetirement) => void;
}
export interface SubmissionHandle {
    readonly requestId: SessionRequestId;
    abandon(): void;
}
export interface ProjectionsFace {
    faceOf(key: string): ObservableSnapshot<unknown>;
}
export interface ISession {
    readonly sessionId: SessionId;
    readonly projections: ProjectionsFace;
    beginSubmission(input: BeginSubmissionInput): SubmissionHandle;
    prompt(content: PromptContentPart[], mode: 'queue' | 'steer', signal?: AbortSignal, requestId?: SessionRequestId): Promise<RemoteResult<{
        accepted: true;
    }>>;
    readAttachment(attachment: ImageAttachmentRef): Promise<RemoteResult<{
        attachment: ImageAttachmentRef;
        data: Uint8Array;
    }>>;
    updateQueue(itemId: MessageId, action: QueueAction): Promise<RemoteResult<{
        accepted: true;
    }>>;
    cancel(): Promise<RemoteResult<{
        accepted: true;
    }>>;
    rename(title: string): Promise<RemoteResult<{
        title: string;
        seq: SessionSeq;
    }>>;
    loadOlder(options?: {
        deferConsumption?: boolean;
    }): Promise<void>;
    consumeOlder(): boolean;
    loadThrough(seq: SessionSeq): Promise<void>;
    command(line: string): Promise<RemoteResult<{
        matched: boolean;
    }>>;
}
export type SessionFace = ISession & ObservableSnapshot<SessionSnapshot>;
