import type {Component} from "svelte";
import type {TrajectoryCellProps} from "../client-modules/packages/client/ui-trajectory/src/client/trajectory-record.js";
import type {TrajectoryTranslate} from "../client-modules/packages/client/ui-trajectory/src/client/locales.js";
export type {AssistantMetricDetail, TrajectoryCellKind, TrajectoryCellProps} from "../client-modules/packages/client/ui-trajectory/src/client/trajectory-record.js";
export {formatElapsedSeconds} from "../client-modules/packages/client/ui-trajectory/src/client/trajectory-record.js";
export declare const TrajectoryCell: Component<TrajectoryCellProps & { t: TrajectoryTranslate }>;
