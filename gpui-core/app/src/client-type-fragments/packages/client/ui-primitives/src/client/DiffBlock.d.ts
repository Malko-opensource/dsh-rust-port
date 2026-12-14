/// <reference types="react" preserve="true" />
import { type CodeToolbarLabels } from "./CodeToolbar.js";
export interface DiffHunk {
    /** The changed file's path, drawn verbatim as the hunk's header (the tool's model-facing path). */
    path: string;
    /** Prior content including context, or `null` when no prior content is available. */
    oldText: string | null;
    /** Content after the change, including any shared context. */
    newText: string;
}
export interface DiffBlockProps {
    /** One entry per applied hunk, in file order; empty renders nothing. */
    diffs: DiffHunk[];
    /** Localized chrome supplied by the owning render site. */
    labels: DiffBlockLabels;
    /** Height cap in body lines before the middle collapses (default {@link DEFAULT_DIFF_MAX_LINES}). */
    maxLines?: number | undefined;
    /** Extra class merged onto the wrapper (callers position; this component draws). */
    className?: string | undefined;
}
export interface DiffBlockLabels extends CodeToolbarLabels {
    copy: string;
    copied: string;
    collapseAria: string;
    expandAria: (hidden: number) => string;
    collapse: string;
    expand: (hidden: number) => string;
}
export {};
