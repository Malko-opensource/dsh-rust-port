/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { UserTextRule } from "../contract/user-text.js";
declare module "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface UserTextDataMap {
        session: {
            readonly label: string;
        };
    }
    interface UserTextFacts {
        sessionLabels: readonly string[];
    }
}
export declare const sessionReferenceRule: UserTextRule<'session'>;
