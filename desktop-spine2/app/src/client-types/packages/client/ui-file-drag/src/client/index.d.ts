/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-layout/src/client/index.js";
import type {} from "../../../locale/src/client/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { FileDragActions } from "../../../../../../client-modules/packages/client/ui-primitives/src/client/file-drag-actions.js";
export interface FileDragService {
    readonly actions: FileDragActions;
    readonly read: (transfer: DataTransfer) => File | undefined;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        fileDrag: FileDragService;
    }
}
export declare const inject: string[];
export declare function apply(ctx: Context): void;
