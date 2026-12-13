/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { ToolResultNode } from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { ToolCallBlock } from "../../../../../ui-conversation/src/client/contract/records.js";
export interface ParsedToolCall {
    name: string;
    args: Record<string, unknown>;
}
export declare function parsedToolCall(block: ToolCallBlock): ParsedToolCall | null;
export declare function singleResultText(block: ToolResultNode): string | undefined;
