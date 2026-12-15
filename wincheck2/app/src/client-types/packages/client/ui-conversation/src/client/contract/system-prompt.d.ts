import type { SessionEvent } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { EffectiveSystemSection, SystemPromptNode } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js";
interface SectionRecords {
    readonly reset: boolean;
    readonly active: readonly EffectiveSystemSection[];
    readonly retired: readonly string[];
}
interface PositionedSystem {
    readonly position: number;
    readonly node: SystemPromptNode;
    readonly records?: SectionRecords;
}
export interface SystemPromptState {
    readonly firstSeq: number;
    readonly uncertain: boolean;
    readonly nodes: readonly PositionedSystem[];
    readonly replacements: ReadonlyMap<number, number>;
    readonly effective: SystemPromptNode | undefined;
    readonly introduced: SystemPromptNode | undefined;
    readonly sections: readonly EffectiveSystemSection[] | undefined;
}
export type SystemPromptInspector = (previous: SystemPromptState | undefined, event: SessionEvent) => SystemPromptState;
export declare function inspectSystemPrompt(previous: SystemPromptState | undefined, event: SessionEvent): SystemPromptState;
export {};
