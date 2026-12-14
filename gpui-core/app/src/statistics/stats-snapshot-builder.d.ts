/** View target builder turning published nodes into turn rows. */
import type { Context } from "../ported/vendor/cordis/src/index.js";
import type { ConversationViewDefinition } from "../client-types/packages/client/ui-conversation/src/client/index.js";
import type { StatsSnapshot, StatsViewNode } from "../client-modules/packages/experimental/client-ui-stats/src/client/stats-contract.js";
/** Stable snapshot used before a Session assembled any performance node. */
export declare const EMPTY_STATS_SNAPSHOT: StatsSnapshot;
/** The `stats` target every Definition publishes into. */
export declare const statsViewDefinition: ConversationViewDefinition<StatsViewNode, StatsSnapshot>;
/**
 * Register the target builder. The registration rides the caller's fiber
 * effect, so unloading the plugin drops the target with it.
 * @param ctx - client root context.
 */
export declare function registerStatsConversationView(ctx: Context): void;
