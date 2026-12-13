import type { ToolCallBlock, ToolResultNode } from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { LocaleKeysOf, TranslateNS } from "../../../../../ui-slots/src/client/index.js";
export type { ToolCallBlock } from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
export type ToolRowVariant = 'search' | 'read' | 'bash' | 'write' | 'edit' | 'code' | 'others';
export type ToolRowState = 'preparing' | 'running' | 'ok' | 'error' | 'stopped';
export interface AutoReviewDenial {
    reason: string | null;
}
type ToolTitleKey = Extract<LocaleKeysOf<'conversation'>, `tool.title.${string}` | 'ask.rowTitle' | 'todo.rowTitle'>;
export declare const VARIANT_TITLE_KEYS: {
    readonly search: "tool.title.search";
    readonly read: "tool.title.read";
    readonly bash: "tool.title.bash";
    readonly write: "tool.title.write";
    readonly edit: "tool.title.edit";
    readonly code: "tool.title.code";
    readonly others: "tool.title.generic";
};
export declare function classifyTool(toolName: string): ToolRowVariant;
export declare function toolTitleKey(toolName: string): ToolTitleKey;
export declare const FILE_TARGET_SEPARATOR = ", ";
export declare const FILE_TARGET_MOVE = " \u2192 ";
export interface ToolRowFileTarget {
    readonly id: number;
    readonly from?: string | undefined;
    readonly label: string;
    readonly filePath: string | undefined;
}
export interface ToolRowModel {
    variant: ToolRowVariant;
    titleKey: ToolTitleKey;
    summary: string;
    filePath: string | undefined;
    fileTargets: readonly ToolRowFileTarget[] | undefined;
    bodyRaw: string | null;
    output: string | null;
    errorSummary: string | null;
    autoReviewDenial: AutoReviewDenial | null;
    state: ToolRowState;
}
export declare function resultText(node: ToolResultNode, formatImage?: (image: unknown) => string | undefined): string;
export declare function formatResultImage(image: unknown, t: TranslateNS<'conversation'>): string | undefined;
export declare function formatToolBody(variant: ToolRowVariant, argsRaw: string): string | null;
export declare function toolRowModel(toolName: string, block: ToolCallBlock, cwd?: string, home?: string, formatImage?: (image: unknown) => string | undefined): ToolRowModel;
