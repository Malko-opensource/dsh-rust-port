import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
export interface StopTarget {
    readonly sessionId: SessionId;
    readonly turn: number;
    readonly generation: object;
    readonly region: Element;
    readonly cancel: () => void;
}
export declare class StopSequence {
    private readonly intervalMs;
    private readonly release;
    private first;
    private timer;
    constructor(intervalMs: () => number, release: () => void);
    reset(): void;
    press(target: StopTarget): boolean;
}
