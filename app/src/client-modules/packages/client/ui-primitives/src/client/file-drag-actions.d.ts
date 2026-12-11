import type { DragFileName } from "../../../../../../client-types/packages/util/file-drag/src/index.js";
export type FileDragSource = DragFileName & {
    readonly resourceAddress?: string | undefined;
} & ({
    readonly kind: 'blob';
    readonly blob: Blob;
} | {
    readonly kind: 'url';
    readonly url: string;
});
export interface PreparedFileDrag {
    start(transfer: DataTransfer, source: HTMLElement): boolean;
    release(): void;
}
export interface FileDragActions {
    prepare(source: FileDragSource, signal: AbortSignal): Promise<PreparedFileDrag>;
    reportFailure(): void;
}
