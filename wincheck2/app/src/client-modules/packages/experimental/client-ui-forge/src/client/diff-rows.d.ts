import type { ForgeDiffFile, ForgeDiffHunk } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
export type DiffRow = {
    readonly kind: 'add';
    readonly old: null;
    readonly new: number;
    readonly text: string;
} | {
    readonly kind: 'del';
    readonly old: number;
    readonly new: null;
    readonly text: string;
} | {
    readonly kind: 'context';
    readonly old: number;
    readonly new: number;
    readonly text: string;
};
export interface SplitCell {
    readonly kind: DiffRow['kind'];
    readonly no: number;
    readonly text: string;
}
export interface SplitRow {
    readonly left: SplitCell | null;
    readonly right: SplitCell | null;
}
export declare const EXPAND_STEP = 20;
export interface GapReveal {
    readonly top: number;
    readonly bottom: number;
}
export type GapExpansion = 'down' | 'up' | 'all';
export type GapEdge = 'leading' | 'middle' | 'trailing';
export type DiffSegment = {
    readonly kind: 'rows';
    readonly rows: readonly DiffRow[];
} | {
    readonly kind: 'gap';
    readonly index: number;
    readonly count: number | null;
    readonly edge: GapEdge;
    readonly from: number;
    readonly to: number | null;
    readonly offset: number;
} | {
    readonly kind: 'folded';
    readonly hunks: readonly number[];
};
export declare function hunkRows(hunk: ForgeDiffHunk): DiffRow[];
export declare function splitRows(rows: readonly DiffRow[]): SplitRow[];
export declare function textLines(text: string): string[];
export declare function matchesHunks(lines: readonly string[], hunks: readonly ForgeDiffHunk[]): boolean;
export declare function segmentsOf(file: ForgeDiffFile, lines: readonly string[] | undefined, open: ReadonlyMap<number, GapReveal>, folded?: ReadonlySet<number>): DiffSegment[];
export declare function revealGap(open: ReadonlyMap<number, GapReveal> | undefined, index: number, expansion: GapExpansion): ReadonlyMap<number, GapReveal>;
export declare function hidesLine(gap: Extract<DiffSegment, {
    kind: 'gap';
}>, side: 'L' | 'R', line: number): boolean;
export declare function drawnLines(file: ForgeDiffFile): number;
