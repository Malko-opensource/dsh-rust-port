import type { AccountUserId } from "../../../../../../gateway/declarations/packages/account/deepseek-account/src/types.js";
import type { ContactConfig } from "../../../../../../client-types/packages/client/ui-settings-account/src/contact-config.js";
export declare function contactUrl(config: ContactConfig, context: {
    uid: AccountUserId | null | undefined;
    version: string | undefined;
    deviceInfo: string;
    width: number;
    height: number;
    pixelRatio: number;
}): string;
