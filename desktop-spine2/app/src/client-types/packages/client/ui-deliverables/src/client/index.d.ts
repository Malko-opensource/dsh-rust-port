/// <reference types="react" preserve="true" />
import type {} from "../../../ui-settings/src/client/config-form.js";
import type {} from "../../../../../../client-modules/packages/client/ui-settings/src/client/contract/slots.js";
import type {} from "../../../ui-context-menu/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/packages/client/connection/src/client/index.js";
import type {} from "../../../locale/src/client/index.js";
import type {} from "../../../ui-conversation/src/client/index.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-sidebar-right/src/client/index.js";
export {};
import "../../../../../../client-modules/packages/client/ui-deliverables/src/client/file-actions.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import { type DeliverablesKey } from "../../../../../../ported/packages/client/ui-deliverables/src/client/locales.ts";
export type { PresentedOpenOutcome, PresentedOpenFailure } from "../../../../../../client-modules/packages/client/ui-deliverables/src/client/present-open.js";
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        'deliverables': DeliverablesKey;
    }
}
export declare const inject: string[];
export declare function apply(ctx: ClientContext): void;
