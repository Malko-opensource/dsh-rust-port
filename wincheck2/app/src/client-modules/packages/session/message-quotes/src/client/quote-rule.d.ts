/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { UserTextRule } from "../../../../client/ui-conversation/src/client/contract/user-text.js";
declare module "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface UserTextDataMap {
        quote: {
            readonly text: string;
        };
    }
}
export declare const quoteRule: UserTextRule<'quote'>;
