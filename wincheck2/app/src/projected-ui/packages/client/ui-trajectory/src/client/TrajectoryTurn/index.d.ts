import type { Component as ProjectedComponent } from "svelte";
import type { ReactNode } from "../../../../../../../presentation-types.js";
import type { TrajectoryTranslate } from "../../../../../../../client-modules/packages/client/ui-trajectory/src/client/locales.js";
export interface TrajectoryTurnProps {
    turn: number;
    children?: ReactNode;
    t: TrajectoryTranslate;
}
export declare const TrajectoryTurn: ProjectedComponent<TrajectoryTurnProps>;
export {};
