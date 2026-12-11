import type {} from "../../../../../gateway/declarations/vendor/cordis/src/events.js";
import type { Volatile } from "../../../../../gateway/declarations/vendor/cosmokit/src/volatile.js";
import type { BusyEnterBehavior } from "../../../../../client-modules/packages/client/ui-conversation/src/submission-settings.js";
export interface ConversationConfig {
    busyEnter: Volatile<BusyEnterBehavior>;
    maxConcurrentFileUploads: Volatile<number>;
}
