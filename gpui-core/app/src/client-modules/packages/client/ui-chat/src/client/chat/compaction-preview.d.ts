import type {} from "../../../../../../../client-types/packages/client/ui-sidebar-documentpreview/src/client/index.js";
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { CompactionRowInjected } from "../../../../../../../client-type-fragments/packages/client/ui-chat/src/client/chat/CompactionItem.js";
export declare function compactionRows(ctx: Context): (sessionId: SessionId) => CompactionRowInjected;
