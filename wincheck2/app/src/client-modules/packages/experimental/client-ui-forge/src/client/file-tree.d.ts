import type { ForgeDiffFile } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
export type ChangedFileNode = {
    readonly kind: 'file';
    readonly path: string;
    readonly name: string;
    readonly file: ForgeDiffFile;
} | {
    readonly kind: 'directory';
    readonly path: string;
    readonly name: string;
    readonly children: readonly ChangedFileNode[];
};
export declare function changedFileTree(files: readonly ForgeDiffFile[]): readonly ChangedFileNode[];
export declare function filesInTreeOrder(nodes: readonly ChangedFileNode[]): readonly ForgeDiffFile[];
export declare function viewedNodes(nodes: readonly ChangedFileNode[], viewed: ReadonlySet<string>): ReadonlySet<string>;
export declare function filterFileTree(nodes: readonly ChangedFileNode[], query: string): readonly ChangedFileNode[];
