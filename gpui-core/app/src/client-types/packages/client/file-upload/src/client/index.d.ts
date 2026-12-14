import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { FileUploadService } from "../../../../../../client-modules/packages/client/file-upload/src/client/contract.js";
export type { FileUploadProgress, FileUploadService } from "../../../../../../client-modules/packages/client/file-upload/src/client/contract.js";
export type { FileUploadReceiptId, FileUploadValue } from "../../../../../../gateway/declarations/packages/client/file-upload/src/types.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        fileUpload: FileUploadService;
    }
}
export declare const inject: string[];
export declare function apply(ctx: Context): void;
