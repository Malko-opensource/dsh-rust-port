/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { UserTextRule } from "../../../ui-conversation/src/client/contract/user-text.js";
interface PathReferenceData {
    readonly path: string;
    readonly label: string;
}
declare module "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface UserTextDataMap {
        file: PathReferenceData;
        folder: PathReferenceData;
    }
}
export declare function mentionPath(mention: string): string;
export declare const fileReferenceRule: UserTextRule<'file'>;
export declare const folderReferenceRule: UserTextRule<'folder'>;
export {};
