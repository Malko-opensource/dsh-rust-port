import type {} from "../client-types/packages/client/locale/src/client/index.js"
import type {} from "../client-types/packages/client/ui-conversation/src/client/index.js"
import type {} from "../client-types/packages/client/ui-renderer/src/client/index.js"
import type {} from "../client-types/packages/client/ui-session/src/client/index.js"
/**
 * Browser performance plugin contributing one entry to the conversation view
 * slot: per-turn and per-step context, timing, cache, and tool-cost columns.
 */
import type { Context } from "../ported/vendor/cordis/src/index.js";
export type { StatsKey } from "../client-modules/packages/experimental/client-ui-stats/src/client/locales.js";
export type { StatsCall, StatsSnapshot, StatsStepMetrics, StatsTurnMetrics } from "../client-modules/packages/experimental/client-ui-stats/src/client/stats-contract.js";
/** Required services: the conversation slot and view registries, Session paging, and the locale service. */
export declare const inject: string[];
/**
 * Client plugin body: register the locale dictionaries, the event Definitions,
 * the view target, and the tab itself. Every registration rides the caller's
 * fiber effect, so unloading the plugin removes the tab with it.
 * @param ctx - client root context.
 */
export declare function apply(ctx: Context): void;
