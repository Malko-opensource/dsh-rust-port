/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-modules/packages/client/ui-session-status/src/client/status.js";
import type {} from "../../../ui-settings/src/client/config-form.js";
import type {} from "../../../../../../client-modules/packages/client/ui-settings/src/client/contract/slots.js";
import type {} from "../../../ui-context-menu/src/client/index.js";
import type {} from "../../../../../../client-modules/packages/client/product-analytics/src/client/index.js";
import type {} from "../../../locale/src/client/index.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-session/src/client/index.js";
export {};
export {};
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SyncedConfig } from "../../../../../../gateway/declarations/packages/client/config/src/types.js";
import type { ConversationConfig } from "../types.js";
import { type ConversationKey } from "../../../../../../ported/packages/client/ui-conversation/src/client/locales.ts";
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        conversation: ConversationKey;
    }
}
export declare const inject: string[];
export declare function apply(ctx: Context, config: SyncedConfig<ConversationConfig>): void;
