import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import { type ChangesSummary } from "../changes.js";
import { HostReadStore } from "../../../../../../ported/packages/client/ui-deliverables/src/client/host-read-store.ts";
export type ChangesSummaryState = ChangesSummary | 'missing' | 'loading';
export declare class ChangesSummaryStore extends HostReadStore<ChangesSummaryState> {
    constructor();
    load(sessionId: SessionId, seq: number): Promise<void>;
}
