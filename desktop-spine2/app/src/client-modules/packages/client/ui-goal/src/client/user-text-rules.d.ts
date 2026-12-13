/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { UserTextRule } from "../../../ui-conversation/src/client/contract/user-text.js";
declare module "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface UserTextDataMap {
        command: {
            readonly name: string;
        };
    }
    interface UserTextFacts {
        readonly commands: readonly {
            readonly start: number;
            readonly end: number;
            readonly name: string;
        }[];
    }
}
export declare const goalCommandReferenceRule: UserTextRule<'command'>;
