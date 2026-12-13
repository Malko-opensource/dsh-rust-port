/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { QuoteSummary } from "../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/QuotePreview.js";
import type { ForgeCommitRange, ForgeDiffFile } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
import type { ForgePanelKey } from "./locales.js";
export interface ReviewComment {
    readonly path: string;
    readonly side: 'L' | 'R';
    readonly startLine: number;
    readonly endLine: number;
    readonly hunk: string;
    readonly body: string;
}
export type ReviewSource = {
    readonly kind: 'local';
    readonly scope: string;
    readonly base: string | null;
    readonly baseRef: string | null;
    readonly commits: ForgeCommitRange | null;
    readonly head?: ReviewHead;
} | {
    readonly kind: 'change';
    readonly url: string;
    readonly headSha: string;
    readonly commits: ForgeCommitRange | null;
};
export interface ReviewSelection {
    readonly source: ReviewSource;
    readonly comment: ReviewComment;
}
export interface ReviewHead {
    readonly key: string;
    readonly name: string;
    readonly root: string | null;
}
export declare function selectReviewLines(file: ForgeDiffFile, side: 'L' | 'R', from: number, to: number): ReviewComment | undefined;
export declare function reviewRange(comment: ReviewComment): string;
export declare function reviewQuoteSummary(comment: ReviewComment): QuoteSummary;
export declare function formatReviewComment(selection: ReviewSelection, index: number): string;
export declare function reviewMatches(selection: ReviewSelection, source: ReviewSource, file: ForgeDiffFile): boolean;
export interface QuoteCopy {
    readonly add: ForgePanelKey;
    readonly added: ForgePanelKey;
    readonly failed: ForgePanelKey;
}
export declare const INPUT_QUOTE_COPY: QuoteCopy;
export declare function settleQuote(result: boolean | Promise<boolean>, done: (accepted: boolean) => void): void;
