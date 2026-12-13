import type { Message } from "../../../../../gateway/declarations/packages/llm/llm/src/index.js";
import { SessionLogOffset, SessionSeq } from "../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SessionEvent, SessionEventType, SurfaceEvent, SurfaceOp } from "../../../../../gateway/declarations/packages/core/session/src/types.js";
export interface SessionMessageProjectionContext {
    nodes: readonly SessionSeq[];
    events: readonly SessionEvent[];
    baseSeq: SessionLogOffset;
    messages: ReadonlyMap<SessionSeq, Message>;
}
export interface SessionMessageProjection<T extends SessionEventType = SessionEventType> {
    type: T;
    project(event: SessionEvent<T>, context: SessionMessageProjectionContext): ReadonlyMap<SessionSeq, Message>;
}
export declare function isSurfaceEligibleType(type: string): boolean;
export declare function isSurfaceEvent(event: SessionEvent): event is SurfaceEvent;
export declare function isAppendSurfaceEvent(event: SessionEvent): event is SurfaceEvent & {
    surfaceOp: 'append';
};
export declare function isReplacementSurfaceEvent(event: SessionEvent): event is SurfaceEvent & {
    surfaceOp: Extract<SurfaceOp, {
        op: 'replace';
    }>;
};
export declare function deriveEventMessage(event: SessionEvent, projectedMessages?: ReadonlyMap<SessionSeq, Message>): Message | null;
export declare function validateSessionEventData(event: Pick<SessionEvent, 'type' | 'data'>, subject: string): void;
export interface SurfaceFoldReplacement {
    seq: SessionSeq;
    start: SessionSeq;
    end: SessionSeq;
    shadowedSeqs: SessionSeq[];
}
export interface SurfaceFoldResult {
    nodes: SessionSeq[];
    replacements: SurfaceFoldReplacement[];
    projectedMessages: ReadonlyMap<SessionSeq, Message>;
}
export interface SystemSurfaceNode {
    readonly seq: SessionSeq;
    readonly isEmpty: boolean;
}
export interface SessionSurface {
    readonly nodes: readonly SessionSeq[];
    readonly systemNodes: readonly SystemSurfaceNode[];
    readonly replaceGeneration: number;
    readonly contentGeneration: number;
}
export declare function validateSurfaceMetadata(event: SessionEvent): SurfaceOp | undefined;
export declare function foldSurface(events: readonly SessionEvent[], projections?: readonly SessionMessageProjection[]): SurfaceFoldResult;
export declare class SurfaceManager implements SessionSurface {
    private log;
    private readonly baseSeq;
    private readonly projections;
    private _state;
    private _lastProcessedSeq;
    private _pendingPlan;
    constructor(log: readonly SessionEvent[], baseSeq?: SessionLogOffset, projections?: readonly SessionMessageProjection[]);
    validateNext(event: SessionEvent): void;
    prepareBatch(events: readonly SessionEvent[]): () => void;
    get replaceGeneration(): number;
    get contentGeneration(): number;
    deriveEventMessage(event: SessionEvent): Message | null;
    get nodes(): readonly SessionSeq[];
    get systemNodes(): readonly SystemSurfaceNode[];
    private _processDelta;
    private _assertProjections;
}
