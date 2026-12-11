import type { HTMLAttributes, ReactNode } from "../../../../../../../presentation-types.js";
import type { FileDragActions } from "../../../../../../../client-modules/packages/client/ui-primitives/src/client/file-drag-actions.js";
import type { ImageLightboxLabels } from "../ImageLightbox.js";
export type MarkdownExternalLinkHandler = (href: string) => void;
export type MarkdownMenuTarget = {
    kind: 'file';
    path: string;
    line?: number;
} | {
    kind: 'url';
    url: string;
} | {
    kind: 'image';
    url: string;
    path?: string;
    name?: string;
    mediaType?: string;
};
export interface MarkdownDelegateFenceInfo {
    /**
     * The info string's language word, cut at its first character outside
     * letters, digits, `_`, and `-`, then lowercased (`c++` yields `c`).
     */
    readonly lang: string;
    /** The fence body without its closing newline. */
    readonly code: string;
    /** The surrounding document is still streaming, so `code` may still change. */
    readonly streaming: boolean;
    /** The info string after the language word, as the author wrote it; absent when the fence names only a language. */
    readonly meta?: string | undefined;
}
export interface MarkdownDelegate {
    /** Open an object menu without executing its normal activation. */
    readonly getTriggerProps?: ((target: MarkdownMenuTarget) => Pick<HTMLAttributes<HTMLElement>, 'onContextMenu' | 'onKeyDown' | 'tabIndex'>) | undefined;
    /**
     * Image previews for decoded local paths in this owner's workspace. The renderer
     * appends a per-mount `load` query parameter to `api/file` route URLs.
     */
    readonly fileImages?: {
        fileDrag: FileDragActions;
        resolve: (path: string) => string | undefined;
        resourceAddress?: ((path: string) => string) | undefined;
        labels: ImageLightboxLabels & {
            open: string;
            loading: string;
            failed: string;
        };
    } | undefined;
    /** Ordinary HTTP(S) activation; absent handlers retain native anchor behavior. */
    readonly openExternalLink?: MarkdownExternalLinkHandler | undefined;
    /**
     * Open a decoded local destination from settled Markdown; absent handlers leave plain text.
     * @param path - Absolute or workspace-relative file path.
     * @param options - First line to reveal when the destination specifies a line or range.
     */
    readonly openFile?: ((path: string, options?: {
        line?: number;
    }) => void) | undefined;
    /**
     * Render one fence whose language is final: it has a language and content.
     * Absent, the document renders fences with its built-in code and math blocks;
     * present, the owner renders every such fence, including `diff` and `math`.
     * @param fence - language, body, and streaming state.
     * @returns the rendered block.
     */
    readonly renderCode?: ((fence: MarkdownDelegateFenceInfo) => ReactNode) | undefined;
}
export interface MarkdownDelegateProviderProps extends MarkdownDelegate {
    readonly children: ReactNode;
}
export {};
