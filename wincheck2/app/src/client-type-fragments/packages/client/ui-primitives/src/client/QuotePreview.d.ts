/// <reference types="react" preserve="true" />
export interface QuotePreviewRemoval {
    /** Localized accessible name for the removal button. */
    readonly label: string;
    /** Remove the complete owning quote node. */
    readonly onRemove: () => void;
}
export interface QuoteSummary {
    /** Short inline label shown before `body` in place of the exact text; assistive technology reads `title` and `detail` instead. */
    readonly label: string;
    /** First popover line, such as a file path; also the label's accessible text. */
    readonly title: string;
    /** Secondary popover line, such as a line range. */
    readonly detail?: string | undefined;
    /** Main text, such as a user's comment, shown inline after `label` and in full in the popover. */
    readonly body: string;
}
export interface QuotePreviewProps {
    /** Exact selected text rendered inline on one ellipsized line and in full in the popover, unless `summary` replaces it. */
    readonly text: string;
    /** Readable replacement for `text`: its label and body render inline and the popover shows its fields. */
    readonly summary?: QuoteSummary | undefined;
    /** Composer-only removal action; omit for inert sent quotes. */
    readonly removal?: QuotePreviewRemoval | undefined;
}
export {};
