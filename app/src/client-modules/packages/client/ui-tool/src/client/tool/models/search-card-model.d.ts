/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { SearchBlockProps } from "../../../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/SearchBlock.js";
import type { ToolCallBlock } from "../../../../../ui-conversation/src/client/contract/records.js";
type DistributiveOmit<T, K extends keyof T> = T extends unknown ? Omit<T, K> : never;
type SearchBlockModelProps = DistributiveOmit<SearchBlockProps, 'labels' | 'maxLines' | 'className'>;
export declare const CHAT_SEARCH_MAX_LINES = 8;
export interface SearchCardModel {
    card: SearchBlockModelProps;
    recovery: string | undefined;
}
export declare function searchCardModel(block: ToolCallBlock): SearchCardModel | null;
export {};
