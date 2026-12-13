import type { DeepseekChatImportResponse } from "../../../../../../gateway/declarations/packages/experimental/deepseek-chat-import/src/types.js";
export type UploadProgress = {
    readonly phase: 'uploading';
    readonly fraction: number;
} | {
    readonly phase: 'reading';
} | {
    readonly phase: 'importing';
    readonly done: number;
    readonly total: number;
};
export type UploadAnswer = DeepseekChatImportResponse | {
    readonly ok: false;
    readonly transport: string;
};
export declare function uploadArchive(file: Blob, workspaceId: string, onProgress: (progress: UploadProgress) => void, signal: AbortSignal): Promise<UploadAnswer>;
