/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { UserTextRule } from "../../../ui-conversation/src/client/contract/user-text.js";
declare module "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface UserTextDataMap {
        skill: {
            readonly name: string;
        };
    }
    interface UserTextFacts {
        readonly skillNames: readonly string[];
    }
}
export declare const skillReferenceRule: UserTextRule<'skill'>;
