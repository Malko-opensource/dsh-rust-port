import type {} from "mdast-util-math";
/// <reference types="react" preserve="true" />
import type { HTMLAttributes } from "../../../../../../../presentation-types.js";
import type * as Md from 'mdast';
import type { CodeToolbarLabels } from "../CodeToolbar.js";
export {};
export interface MarkdownCodeLabels {
    /** Copy-button idle label. */
    copyLabel: string;
    /** Copy-button label during the post-copy confirmation window. */
    copiedLabel: string;
    /** Shared card controls; omitted for custom toolbar layouts. */
    toolbarLabels?: CodeToolbarLabels | undefined;
}
export interface MarkdownLabels {
    code: MarkdownCodeLabels;
    footnotes: string;
}
export interface ReferenceTargets {
    /** Link/image definitions keyed by upper-cased identifier. */
    definitions: Map<string, Md.Definition>;
    /** Footnote definitions keyed by upper-cased identifier. */
    footnotes: Map<string, Md.FootnoteDefinition>;
}
export interface MarkdownPathImages {
    /**
     * Resolve one authored image destination.
     * @param value - The destination exactly as the markdown author wrote it.
     * @returns A displayable absolute URL, or undefined when the destination
     * names no displayable image — it then stays inert alt text. The renderer
     * appends a per-mount `load` query parameter to `api/file` route results.
     */
    resolve(value: string): string | undefined;
}
export interface MarkdownFileMentions {
    /**
     * Resolve one inline-code token.
     * @param value - The authored token, exactly as written.
     * @returns The opener with its accessible label and full-path title, or
     * undefined when the token names no known file — it then stays inert code.
     */
    resolve(value: string): {
        open: () => void;
        contextMenuProps?: Pick<HTMLAttributes<HTMLElement>, 'onContextMenu' | 'onKeyDown' | 'tabIndex'>;
        label: string;
        title: string;
    } | undefined;
}
export interface MarkdownRenderContext {
    /** Streaming arm: fences highlight incrementally as they grow; TeX (including ```math fences) stays literal until the settled pass. */
    readonly streaming: boolean;
    /** Localized fence copy-button labels. */
    readonly labels: MarkdownLabels;
    /** Inside a blockquote's children: tables there always fill the quote's width. */
    readonly inBlockquote?: boolean;
    /** Inline-code file mentions; absent wherever no opener vocabulary exists. */
    readonly fileMentions: MarkdownFileMentions | undefined;
    /** Local-path image vocabulary; absent wherever no rewriting owner exists. */
    readonly pathImages: MarkdownPathImages | undefined;
    /** Raw HTML renders nothing instead of literal text. */
    readonly omitHtml: boolean;
    /** Inside an anchor's children: interactive mentions must not nest there. */
    readonly inLink?: boolean;
    /** Reference targets visible to this pass. */
    readonly targets: ReferenceTargets;
    /** Footnote identifiers in first-reference order; a footnote's number is its 1-based index here. */
    readonly footnoteOrder: string[];
    /** References rendered per identifier; drives the section's back-reference count. */
    readonly footnoteCounts: Map<string, number>;
}
export {};
