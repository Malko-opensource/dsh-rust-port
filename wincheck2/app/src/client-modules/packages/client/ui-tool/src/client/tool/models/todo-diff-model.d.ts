/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
/** Todo changes relative to the preceding recorded write. */
import type { ToolCallBlock } from "../../../../../ui-conversation/src/client/contract/records.js";
import type { TranslateNS } from "../../../../../ui-slots/src/client/index.js";
import type { ToolDetailsModel } from "../../../../../../../../client-type-fragments/packages/client/ui-tool/src/client/tool/components/ToolDetails.js";
import type { TodoBaseline } from "./todo-history.js";
/**
 * Compare this write with its predecessor in the loaded call history.
 * @param block - The write being displayed.
 * @param baseline - List recorded before this call, or undefined when its start is unavailable.
 * @param hasMore - Whether older unloaded history may contain a preceding list.
 * @param t - Conversation dictionary translator.
 * @returns Details and a change summary, or null for generic Tool output.
 */
export declare function todoDiffModel(block: ToolCallBlock, baseline: TodoBaseline | undefined, hasMore: boolean, t: TranslateNS<'conversation'>): {
    details: ToolDetailsModel;
    summary: string | null;
} | null;
