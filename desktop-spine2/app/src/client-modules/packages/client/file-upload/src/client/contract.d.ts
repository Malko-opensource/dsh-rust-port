import type { ImageMediaType } from "../../../../../../gateway/declarations/packages/attachment/attachment/src/types.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { FileUploadValue, ImageUploadValue } from "../../../../../../gateway/declarations/packages/client/file-upload/src/types.js";
export type FileUploadBody = Blob | ReadableStream<Uint8Array>;
export interface FileUploadProgress {
    readonly loaded: number;
    readonly total?: number;
}
export interface FileUploadService {
    upload(sessionId: SessionId, data: Blob | Uint8Array | ReadableStream<Uint8Array>, name?: string, signal?: AbortSignal, onProgress?: (progress: FileUploadProgress) => void): Promise<RemoteResult<FileUploadValue>>;
    uploadImage(sessionId: SessionId, data: Blob, mediaType: ImageMediaType, name?: string, signal?: AbortSignal, onProgress?: (progress: FileUploadProgress) => void): Promise<RemoteResult<ImageUploadValue>>;
}
