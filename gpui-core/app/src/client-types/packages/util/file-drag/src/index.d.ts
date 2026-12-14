import type { Branded } from "../../brand/src/index.js";
export declare const FILE_DRAG_TOKEN_TYPE = "application/x-dsh-file";
export type FileDragHandle = Branded<'FileDragHandle'>;
export type FileDragRequestId = Branded<'FileDragRequestId'>;
export interface DragFileName {
    readonly name?: string | undefined;
    readonly mediaType: string;
    readonly outputExtension?: string | undefined;
}
export type DesktopFileSource = DragFileName & ({
    readonly kind: 'bytes';
    readonly bytes: Uint8Array;
} | {
    readonly kind: 'resource';
    readonly address: string;
    readonly sha256?: string;
    readonly size?: number;
});
export interface DesktopFileDrag {
    prepare(this: void, source: DesktopFileSource, requestId: FileDragRequestId): Promise<FileDragHandle | undefined>;
    cancel(this: void, requestId: FileDragRequestId): void;
    start(this: void, handle: FileDragHandle): Promise<boolean>;
    release(this: void, handle: FileDragHandle): void;
}
export declare function resolveDragFileName(request: DragFileName): string;
