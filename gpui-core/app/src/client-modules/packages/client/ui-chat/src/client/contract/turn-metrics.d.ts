import type { AssistantMessageNode } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
export interface StepReading {
    ttftMs: number | null;
    decodeMs: number | null;
    outputTokens: number | null;
}
type AssistantNode = AssistantMessageNode;
export declare function assistantStepReading(node: AssistantNode): StepReading;
export {};
