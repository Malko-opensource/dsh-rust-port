/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { DiffBlockProps } from "../../../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/DiffBlock.js";
import type { ToolCallBlock } from "../../../../../ui-conversation/src/client/contract/records.js";
export declare const CHAT_DIFF_MAX_LINES = 9;
export interface DiffCardModel {
    card: Pick<DiffBlockProps, 'diffs'>;
}
export declare function diffCardModel(block: ToolCallBlock): DiffCardModel | null;
