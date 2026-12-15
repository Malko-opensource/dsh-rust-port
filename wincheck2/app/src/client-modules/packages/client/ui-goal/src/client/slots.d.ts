import type { RemoteResult } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { HostObservable } from "../../../ui-slots/src/client/index.js";
import type { GoalActivation, GoalId } from "../../../../../../gateway/declarations/packages/goal/goal/src/client.js";
export interface GoalLocalFailure {
    readonly ok: false;
    readonly error: {
        readonly code: 'no-current-goal';
        readonly message: string;
    };
}
export type GoalActionResult = RemoteResult<unknown> | GoalLocalFailure;
export interface GoalActivationSnapshot {
    readonly id?: GoalId;
    readonly revision?: number;
    readonly activation?: GoalActivation;
}
export interface GoalActivationInjected {
    readonly hooks: {
        readonly goalActivation: HostObservable<GoalActivationSnapshot>;
    };
}
export interface GoalBarActions {
    onEdit: (objective: string) => Promise<GoalActionResult>;
    onPause: () => Promise<GoalActionResult>;
    onResume: () => Promise<GoalActionResult>;
    onClear: () => Promise<GoalActionResult>;
}
export type GoalBarInjected = GoalBarActions & GoalActivationInjected;
