import type { RemoteResult } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { ScheduleDeleteInactiveResult } from "../../../../../../gateway/declarations/packages/schedule/schedule/src/client.js";
export type ClearEndedOutcome = {
    readonly cleared: true;
    readonly count: number;
} | {
    readonly cleared: false;
};
export interface ClearEndedDependencies {
    readonly removeInactive: () => Promise<RemoteResult<ScheduleDeleteInactiveResult>>;
    readonly refresh: () => Promise<void>;
}
export declare function createClearEnded(deps: ClearEndedDependencies): () => Promise<ClearEndedOutcome>;
