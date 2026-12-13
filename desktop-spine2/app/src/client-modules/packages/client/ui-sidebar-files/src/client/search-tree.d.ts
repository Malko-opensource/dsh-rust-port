import type { DirLevel, FilesTreeState } from "./store.js";
export interface SearchMatch {
    readonly path: string;
    readonly type: DirLevel['entries'][number]['type'];
}
export declare function buildSearchTree(root: string, entries: readonly SearchMatch[]): FilesTreeState;
export declare function matchRanges(name: string, query: string): readonly (readonly [number, number])[];
