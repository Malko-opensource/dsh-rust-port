import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SystemPromptState } from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { TrajectoryRequestHeaderState } from "./trajectory-contract.js";
export interface TrajectorySystemMessageState extends SystemPromptState {
    readonly header?: TrajectoryRequestHeaderState;
}
export declare function registerTrajectoryRequestHeaderDefinition(ctx: Context): void;
