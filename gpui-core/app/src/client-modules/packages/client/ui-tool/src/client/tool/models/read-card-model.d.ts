/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { ReadBlockProps } from "../../../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/ReadBlock.js";
import type { ToolCallBlock } from "../../../../../ui-conversation/src/client/contract/records.js";
export declare const CHAT_READ_MAX_LINES = 8;
export type ReadCardModel = Pick<ReadBlockProps, 'label' | 'lines' | 'totalLines' | 'lang'>;
export declare function readCallLine(block: ToolCallBlock): number | undefined;
export declare function readCardModel(block: ToolCallBlock, sessionCwd?: string, home?: string): ReadCardModel | null;
