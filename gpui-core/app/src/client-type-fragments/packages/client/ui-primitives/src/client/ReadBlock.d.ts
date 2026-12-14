/// <reference types="react" preserve="true" />
import { type CodeToolbarLabels } from "./CodeToolbar.js";
export interface ReadBlockLine {
    /** 1-based line number in the file (a window past an offset keeps the file's own numbering). */
    number: number;
    /** The line's text, already truncated to the read tool's per-line cap. */
    text: string;
}
export interface ReadBlockProps {
    /** Banner label (the file path, or a tool-supplied replacement title); omitted draws no label. */
    label?: string | undefined;
    /** The returned window's lines, in file order, each keeping its file line number. */
    lines: readonly ReadBlockLine[];
    /** Localized chrome supplied by the owning render site. */
    labels: ReadBlockLabels;
    /** Exact total line count in the file, for the "showing N of M" note when the read is a window. */
    totalLines: number;
    /** Grammar hint (a file-extension-derived language id); unknown or absent = plain monospace. */
    lang?: string | undefined;
    /** Height cap in content lines before the middle collapses (default {@link DEFAULT_READ_MAX_LINES}). */
    maxLines?: number | undefined;
    /** Extra class merged onto the wrapper (callers position; this component draws). */
    className?: string | undefined;
}
export interface ReadBlockLabels extends CodeToolbarLabels {
    window: (shown: number, total: number) => string;
    copy: string;
    copied: string;
    collapseAria: string;
    expandAria: (hidden: number) => string;
    collapse: string;
    expand: (hidden: number) => string;
}
export {};
