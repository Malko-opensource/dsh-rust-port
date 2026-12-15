import type { Component as ProjectedComponent } from "svelte";
import type { TrajectoryTranslate } from "../../../../../../../client-modules/packages/client/ui-trajectory/src/client/locales.js";
export interface TrajectoryTurnHeaderProps {
    turn: number;
    t: TrajectoryTranslate;
}
export declare const TrajectoryTurnHeader: ProjectedComponent<TrajectoryTurnHeaderProps>;
export {};
