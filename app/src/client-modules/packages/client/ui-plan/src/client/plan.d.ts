import type {} from "../../../../../../client-types/packages/core/tool-registry-ptc/src/client.js";
import type { ToolCallId } from "../../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { SessionAddress } from "../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
export interface PlanDocument {
    readonly markdown: string;
    readonly title: string;
}
export interface SubmittedPlan extends PlanDocument {
    readonly callId: ToolCallId;
}
export interface PlanAddress {
    readonly session: SessionAddress;
    readonly callId: ToolCallId;
}
export declare function submittedPlan(event: {
    readonly type: string;
    readonly data: unknown;
}): SubmittedPlan | undefined;
export declare function planAddress(target: PlanAddress): string;
export declare function parsePlanAddress(address: string): PlanAddress | undefined;
