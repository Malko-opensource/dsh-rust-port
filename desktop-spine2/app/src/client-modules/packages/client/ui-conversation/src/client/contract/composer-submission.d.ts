import type { BusyEnterBehavior } from "../../submission-settings.js";
export type { BusyEnterBehavior } from "../../submission-settings.js";
export type InputSubmitMode = BusyEnterBehavior;
export type ComposerSubmitGesture = 'enter' | 'accelerated';
export interface MessageSubmissionState {
    readonly sessionId?: import("../../../../../../../gateway/declarations/packages/core/session/src/types.js").SessionId;
    readonly model?: {
        readonly provider: string;
        readonly name: string;
        readonly effort?: string;
    };
    readonly runMode: 'default' | 'plan' | 'goal';
    readonly running: boolean;
    readonly newSession: boolean;
    readonly agentPreset?: string;
}
export interface MessageSubmission {
    readonly timestamp: number;
    readonly source?: 'click' | 'enter';
    readonly mode: InputSubmitMode;
    readonly state?: MessageSubmissionState;
}
