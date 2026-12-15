/// <reference types="react" preserve="true" />
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { TabId } from "../../../../ui-dockkit/src/client/contract/types.js";
export declare function retainDocumentTabs(ctx: Context): (tabId: TabId, signal: AbortSignal, forget: (tabId: TabId) => void) => void;
