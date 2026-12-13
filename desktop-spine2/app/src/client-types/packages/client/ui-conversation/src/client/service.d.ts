import type {} from "../../../file-upload/src/client/index.js";
import { Service } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SessionFace } from "../../../../api/session-controller/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { ComposerAttachment, DraftFileUpload } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/slots.js";
import type { QueueAction } from "../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
import type { MessageId } from "../../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { ComposerBlocks } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/composer-blocks.js";
import type { DraftAttachmentId, DraftAttachmentSerializationResult, SessionInputResolver, SubmitOutcome } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/input.js";
import type { InputSubmitMode } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/composer-submission.js";
export interface IConversation {
    readonly input: SessionInputResolver;
    readonly blocks: ComposerBlocks;
    send(text: string): Promise<void>;
    updateQueue(itemId: MessageId, action: QueueAction): Promise<void>;
    cancel(): Promise<void>;
    loadOlder(): Promise<void>;
}
export declare class UnsupportedImageMediaTypeError extends Error {
    readonly mediaType: string;
    constructor(mediaType: string);
}
export declare class ConversationController extends Service implements IConversation {
    readonly input: SessionInputResolver;
    readonly blocks: ComposerBlocks;
    readonly fileUploads: SnapshotStore<Record<string, DraftFileUpload>>;
    private readonly draftAttachments;
    private readonly fileUploadOperations;
    private readonly pendingFileUploads;
    private readonly fileUploadQueue;
    private activeFileUploads;
    private readonly maxConcurrentFileUploads;
    constructor(ctx: Context, config: {
        input: SessionInputResolver;
        blocks: ComposerBlocks;
        maxConcurrentFileUploads: ObservableSnapshot<number | undefined>;
    });
    send(text: string): Promise<void>;
    sendSession(session: SessionFace, text: string, attachmentIds: readonly DraftAttachmentId[], mode: InputSubmitMode, signal?: AbortSignal, accept?: () => void): Promise<SubmitOutcome>;
    createDrafts(sessionId: SessionId, files: readonly File[], uploadImages: boolean): readonly ComposerAttachment[];
    retryFileUpload(sessionId: SessionId, id: DraftAttachmentId): void;
    rebindDraftFiles(sessionId: SessionId, ids: readonly DraftAttachmentId[], uploadImages: boolean): void;
    private beginFileUpload;
    private pumpFileUploads;
    resolveDraftAttachments(ids: readonly DraftAttachmentId[]): readonly ComposerAttachment[];
    serializeDraftAttachments(attachmentIds: readonly DraftAttachmentId[]): Promise<DraftAttachmentSerializationResult>;
    releaseDraftAttachment(id: DraftAttachmentId): void;
    private dropUpload;
    private forgetUpload;
    releaseDraftAttachments(attachments: readonly ComposerAttachment[]): void;
    updateQueue(itemId: MessageId, action: QueueAction): Promise<void>;
    cancel(): Promise<void>;
    loadOlder(): Promise<void>;
    private scopedSession;
    private scopeId;
    private requireSessions;
    private settleSubmittedAttachments;
    private encodeImage;
}
export declare const IMAGE_MEDIA_TYPES: readonly ["image/png", "image/jpeg", "image/webp", "image/gif"];
export declare function isImageMediaType(value: string): boolean;
