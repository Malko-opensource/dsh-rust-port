/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { QuoteSummary } from "../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/QuotePreview.js";
import type { ForgeAnchor, ForgeReviewThread } from "../../../../../../client-types/packages/experimental/forge/src/types.js";
import type { ForgeCommitRange, ForgeDiffFile } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
export interface ThreadView {
    readonly head: string;
    readonly end: string;
    readonly commits: ForgeCommitRange | null;
}
export type ThreadPlace = {
    readonly kind: 'line';
    readonly side: 'L' | 'R';
    readonly startLine: number;
    readonly endLine: number;
} | {
    readonly kind: 'file';
} | {
    readonly kind: 'outdated';
} | {
    readonly kind: 'elsewhere';
};
export type ThreadFilter = 'unresolved' | 'resolved' | 'all';
export declare const THREAD_FILTERS: readonly ThreadFilter[];
export declare function placeThread(thread: ForgeReviewThread, view: ThreadView): ThreadPlace;
export declare function anchorRange(side: 'L' | 'R', anchor: Pick<ForgeAnchor, 'startLine' | 'endLine'>): string;
export declare function inFileOrder<Item extends {
    readonly place: ThreadPlace;
}>(items: readonly Item[], file: ForgeDiffFile | undefined): Item[];
export declare function passesFilter(thread: ForgeReviewThread, filter: ThreadFilter): boolean;
export declare function hunkExcerpt(hunk: string, side: 'L' | 'R', lines: number): {
    readonly header: string | null;
    readonly lines: readonly string[];
};
export declare function threadQuoteSummary(thread: ForgeReviewThread, range: string | null): QuoteSummary;
export declare function formatThreadQuote(thread: ForgeReviewThread, url: string, index: number): string;
