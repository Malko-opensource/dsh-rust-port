/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { ImageAttachmentRef } from "../../../../../../../../gateway/declarations/packages/attachment/attachment/src/index.js";
import type { ToolCallBlock } from "../../../../../ui-conversation/src/client/contract/records.js";
export interface ImageCardModel {
    path: string;
    images: readonly {
        readonly attachment: ImageAttachmentRef;
    }[];
    extraText: string | null;
}
export declare function imageCardModel(block: ToolCallBlock): ImageCardModel | null;
