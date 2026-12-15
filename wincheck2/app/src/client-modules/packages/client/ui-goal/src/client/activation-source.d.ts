import type { RemoteResult } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { HostObservable } from "../../../ui-slots/src/client/index.js";
import type { GoalActivationChanged, GoalProjection, GoalView } from "../../../../../../gateway/declarations/packages/goal/goal/src/client.js";
import type { GoalActivationSnapshot } from "./slots.js";
export interface GoalActivationDeps {
    readonly projection: HostObservable<GoalProjection | null | undefined>;
    readonly session: HostObservable<{
        readonly running: boolean;
    }>;
    readonly getGoal: () => Promise<RemoteResult<GoalView | undefined>>;
    readonly subscribeActivation: (listener: (goal: GoalActivationChanged['goal']) => void) => () => void;
    readonly subscribeReset: (listener: () => void) => () => void;
}
export declare function createGoalActivationSource(deps: GoalActivationDeps): HostObservable<GoalActivationSnapshot>;
