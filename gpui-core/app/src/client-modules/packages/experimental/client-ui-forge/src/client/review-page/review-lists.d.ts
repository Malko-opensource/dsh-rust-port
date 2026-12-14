import type { ChangeRequestSummary, ForgeFailure, ForgeViewerFilter } from "../../../../../../../client-types/packages/experimental/forge/src/types.js";
import type { SearchKeys } from "../../../../../../../client-types/packages/util/text-search/src/index.js";
import type { ForgeReviewFrame } from "../../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
import type { ForgePanelKey } from "../locales.js";
import { type ChangeRequestTone } from "../status.js";
export declare const REVIEW_FILTERS: readonly ForgeViewerFilter[];
export interface ReviewItem {
    readonly summary: ChangeRequestSummary;
    readonly forge: string;
    readonly host: string;
}
export interface ReviewSection {
    readonly filter: ForgeViewerFilter;
    readonly items: readonly ReviewItem[] | null;
    readonly total: number;
    readonly truncated: boolean;
    readonly pending: boolean;
}
export interface ReviewRepository {
    readonly host: string;
    readonly owner: string;
    readonly name: string;
}
export type ReviewScope = {
    readonly host: string;
} | ReviewRepository;
export interface ReviewHostFailure {
    readonly forge: string;
    readonly host: string;
    readonly failure: ForgeFailure;
    readonly signIn: string | null;
}
export declare function scopeRepository(scope: ReviewScope | null): ReviewRepository | null;
export declare function sameScope(left: ReviewScope | null, right: ReviewScope | null): boolean;
export declare function reviewSections(frame: ForgeReviewFrame | undefined, directOnly: boolean, host: string | null): readonly ReviewSection[];
export declare function reviewFailures(frame: ForgeReviewFrame | undefined, host: string | null): readonly ReviewHostFailure[];
export declare function reviewSearchKeys(item: ReviewItem): SearchKeys;
export declare function reviewRepositories(frame: ForgeReviewFrame | undefined): readonly ReviewRepository[];
export declare function reviewListsComplete(frame: ForgeReviewFrame | undefined): boolean;
export declare function mergeRepositories(...groups: readonly (readonly ReviewRepository[])[]): readonly ReviewRepository[];
export interface ReviewHint {
    readonly key: ForgePanelKey;
    readonly params: Readonly<Record<string, string>>;
    readonly tone: 'error' | 'success' | undefined;
}
export declare function reviewHint(summary: ChangeRequestSummary, filter: ForgeViewerFilter): ReviewHint | undefined;
export declare function summaryTone(summary: ChangeRequestSummary): ChangeRequestTone;
export declare function pastedUrl(query: string): string | undefined;
export declare function descriptionMarkdown(body: string, images: Readonly<Record<string, string>>): string;
