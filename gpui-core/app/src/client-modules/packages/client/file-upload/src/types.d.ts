import type { FileAttachmentRef, ImageAttachmentRef } from "../../../../../client-types/packages/attachment/attachment/src/types.js";
import type { Branded } from "../../../../../client-types/packages/util/brand/src/index.js";
export interface EncodedFileUploadRequest {
    readonly data: string;
    readonly name?: string;
}
export interface FileUploadValue {
    readonly receiptId: FileUploadReceiptId;
    readonly file: FileAttachmentRef;
}
export interface ImageUploadValue {
    readonly receiptId: FileUploadReceiptId;
    readonly image: ImageAttachmentRef;
}
export type StagedAttachment = {
    readonly type: 'file';
    readonly attachment: FileAttachmentRef;
} | {
    readonly type: 'image';
    readonly attachment: ImageAttachmentRef;
    readonly encodedBytes: number;
};
export type FileUploadReceiptId = Branded<'file-upload-receipt-id'>;
export type FileUploadFetch = (input: string | URL, init: RequestInit) => Promise<Response>;
export interface ClientFileUploadHooks {
    readonly fetch: FileUploadFetch;
}
