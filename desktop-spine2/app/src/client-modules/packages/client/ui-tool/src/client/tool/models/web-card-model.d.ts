/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { WebBlockProps } from "../../../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/WebBlock.js";
import type { ToolCallBlock } from "../../../../../ui-conversation/src/client/contract/records.js";
type DistributiveOmit<T, K extends keyof T> = T extends unknown ? Omit<T, K> : never;
export type WebCardModelProps = DistributiveOmit<WebBlockProps, 'labels' | 'className'>;
export declare function webCardModel(block: ToolCallBlock): WebCardModelProps | null;
export declare function webFetchHref(block: ToolCallBlock): string | undefined;
export {};
