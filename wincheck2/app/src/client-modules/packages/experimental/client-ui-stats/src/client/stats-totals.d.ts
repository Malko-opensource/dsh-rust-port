import type {} from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type {} from "../../../../../../client-types/packages/llm/llm-retry/src/types.js";
import type { SessionStatsProjection } from "../../../../../../client-types/packages/session/session-stats/src/types.js";
import type { TokenUsageProjection } from "../../../../../../client-types/packages/llm/token-meter/src/projection.js";
import type { StatsTotals } from "../../../../../../client-types/packages/experimental/client-ui-stats/src/client/stats-aggregate.js";
export declare function totalsFromProjections(stats: SessionStatsProjection | undefined, usage: TokenUsageProjection | undefined): StatsTotals | null;
