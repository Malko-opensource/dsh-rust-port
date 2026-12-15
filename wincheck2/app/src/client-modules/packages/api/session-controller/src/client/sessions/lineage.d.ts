import type { SessionId, SessionOrigin } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SessionProjectionSummaryValues } from "../../../../../../../gateway/declarations/packages/session/session-projection/src/types.js";
import type { SessionSummary } from "../../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
export interface TitledSessionSummary extends SessionSummary {
    title?: string;
    projectionValues?: Readonly<Partial<SessionProjectionSummaryValues>>;
}
export interface SessionListEntry {
    sessionId: SessionId;
    title?: string;
    updatedAt: number;
    running: boolean;
    blank: boolean;
    parentSessionId?: SessionId;
    origin?: SessionOrigin;
    formatStatus?: SessionSummary['formatStatus'];
    cwd?: string;
    projectionValues?: Readonly<Partial<SessionProjectionSummaryValues>>;
    depth: number;
}
export declare function flattenLineage(summaries: readonly TitledSessionSummary[]): SessionListEntry[];
