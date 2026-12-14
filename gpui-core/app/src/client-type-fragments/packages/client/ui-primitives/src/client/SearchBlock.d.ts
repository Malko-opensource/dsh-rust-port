/// <reference types="react" preserve="true" />
export interface SearchBlockLineMatch {
    /** 1-based line number of the match within its file. */
    lineNumber: number;
    /** The matched line text, as the tool surfaced it. */
    line: string;
}
export interface SearchFileGroup {
    /** The file the matches belong to (the display path). */
    path: string;
    /** The file's matched lines, in output order. */
    matches: SearchBlockLineMatch[];
}
interface SearchBlockCommon {
    /** Localized chrome supplied by the owning render site. */
    labels: SearchBlockLabels;
    /**
     * Whether the tool capped the inline result: the shape carries only the
     * retained results, not every result the search found. The banner summary
     * folds the pre-cap `total` in (`显示 X / 共 N …`) so the card never presents a
     * capped result as complete.
     */
    truncated: boolean;
    /** Total results the search found before capping (equals the retained count when not `truncated`). */
    total: number;
    /** Height cap in rows before the middle collapses (default {@link DEFAULT_SEARCH_MAX_LINES}). */
    maxLines?: number | undefined;
    /** Extra class merged onto the wrapper. */
    className?: string | undefined;
}
export interface SearchBlockLabels {
    pathsSummary: (shown: number, total: number, truncated: boolean) => string;
    matchesSummary: (shown: number, total: number, files: number, truncated: boolean) => string;
    copy: string;
    copied: string;
    noResults: string;
    collapseAria: string;
    expandAria: (hidden: number) => string;
    collapse: string;
    expand: (hidden: number) => string;
}
export interface SearchMatchesBlockProps extends SearchBlockCommon {
    kind: 'matches';
    /** Matched lines grouped by file, in first-seen file order. */
    files: SearchFileGroup[];
}
export interface SearchPathsBlockProps extends SearchBlockCommon {
    kind: 'paths';
    /** The discovered paths, in the tool's result order (the retained page when `truncated`). */
    paths: string[];
}
export type SearchBlockProps = SearchMatchesBlockProps | SearchPathsBlockProps;
export {};
