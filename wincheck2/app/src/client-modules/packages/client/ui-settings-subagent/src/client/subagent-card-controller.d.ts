/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { SettingsFormShell } from "../../../../../../ported/packages/client/ui-primitives/src/client/settings-form/form-model.ts";
import type { SubagentLimitsCardFace, SubagentLimitsCardState } from "../../../../../../client-types/packages/client/ui-settings-subagent/src/client/subagent-limits-card-controller.js";
import type { SubagentModelSelectionCardFace, SubagentModelSelectionCardState } from "./subagent-model-selection-card-controller.js";
export interface SubagentCardFace {
    hooks: SubagentLimitsCardFace['hooks'] & SubagentModelSelectionCardFace['hooks'];
    editLimit: SubagentLimitsCardFace['edit'];
    resetLimit: SubagentLimitsCardFace['resetField'];
    toggleEnabled: SubagentModelSelectionCardFace['toggleEnabled'];
    toggleModel: SubagentModelSelectionCardFace['toggleModel'];
    selectDefault: SubagentModelSelectionCardFace['selectDefault'];
    retryCatalog: SubagentModelSelectionCardFace['retryCatalog'];
    save: () => void;
    discard: () => void;
}
export declare function subagentCardShell(limits: SubagentLimitsCardState, models: SubagentModelSelectionCardState): SettingsFormShell;
export declare function subagentCardFace(limits: SubagentLimitsCardFace, models: SubagentModelSelectionCardFace): SubagentCardFace;
