import type { ContextPressureProjection } from "../../../../../../client-types/packages/llm/token-meter/src/client.js";
export interface ContextOccupancy {
    percent: number;
    usedTokens: number;
    contextWindow: number;
}
export declare function contextOccupancy(pressure: ContextPressureProjection | undefined): ContextOccupancy | null;
