import type { SessionEvent } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
export declare class SteeringHistory {
    private readonly inbox;
    private readonly claimedNextStep;
    reset(): void;
    apply(event: SessionEvent): boolean;
    private applySplice;
}
