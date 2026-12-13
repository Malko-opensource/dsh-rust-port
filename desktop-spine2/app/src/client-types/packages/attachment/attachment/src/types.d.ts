import type { AttachmentId, ImageVariantId } from "./brand.js";
export type { AttachmentId, ImageVariantId } from "./brand.js";
export type ImageMediaType = 'image/png' | 'image/jpeg' | 'image/webp' | 'image/gif';
export interface ImageAttachmentRef {
    attachmentId: AttachmentId;
    mediaType: ImageMediaType;
    bytes: number;
    width: number;
    height: number;
    name?: string;
    originalDimensions?: {
        width: number;
        height: number;
    };
}
export interface FileAttachmentRef {
    attachmentId: AttachmentId;
    name: string;
    bytes: number;
}
export interface EncodedFileAttachment {
    data: string;
    name?: string;
}
export interface SaveFileAttachment {
    data: Uint8Array;
    name?: string;
}
export interface SaveFileStreamAttachment {
    data: AsyncIterable<Uint8Array>;
    signal?: AbortSignal;
    name?: string;
}
export interface ImageAttachmentLimits {
    maxImageBytes: number;
    maxImagesPerMessage: number;
    maxMessageImageBytes: number;
    maxImagePixels: number;
    maxImageDimension: number;
    mediaTypes: readonly ImageMediaType[];
}
export interface EncodedImageAttachment {
    mediaType: ImageMediaType;
    data: string;
    name?: string;
}
export type PromptContentPart = {
    readonly type: 'text';
    readonly text: string;
} | {
    readonly type: 'image';
    readonly mediaType: ImageMediaType;
    readonly data: string;
    readonly name?: string;
};
export type AttachmentAdmissionPart = PromptContentPart | {
    readonly type: 'file';
    readonly attachment: FileAttachmentRef;
} | {
    readonly type: 'image';
    readonly attachment: ImageAttachmentRef;
    readonly encodedBytes: number;
};
export type AdmittedPromptContentPart = {
    readonly type: 'text';
    readonly text: string;
} | {
    readonly type: 'image';
    readonly attachment: ImageAttachmentRef;
} | {
    readonly type: 'file';
    readonly attachment: FileAttachmentRef;
};
export interface SaveImageAttachment {
    data: Uint8Array;
    mediaType: ImageMediaType;
    name?: string;
}
export interface StoredImageAttachment {
    ref: ImageAttachmentRef;
    data: Uint8Array;
}
export interface ImageRequestTarget {
    width: number;
    height: number;
    maxImageBytes: number;
    imageTargetBytes: number;
}
export interface RequestImageAttachment {
    variantId: ImageVariantId;
    attachment: ImageAttachmentRef;
    data: Uint8Array;
    mediaType: ImageMediaType;
    bytes: number;
    width: number;
    height: number;
    depth: 'uchar';
    space: 'srgb';
    hasAlpha: boolean;
}
