import type {} from "../../../../../gateway/declarations/vendor/cordis/src/events.js";
import type { Volatile } from "../../../../../gateway/declarations/vendor/cosmokit/src/volatile.js";
export interface WorkspaceNavigationConfig {
    recentViewLimit: Volatile<number>;
}
