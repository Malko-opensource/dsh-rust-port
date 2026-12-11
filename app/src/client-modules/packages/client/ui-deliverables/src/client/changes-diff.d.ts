import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import { type ChangesDiff } from "../changes.js";
import { HostReadStore } from "../../../../../../ported/packages/client/ui-deliverables/src/client/host-read-store.ts";
export type ChangesDiffState = ChangesDiff | 'missing' | 'error' | 'loading';
export declare class ChangesDiffStore extends HostReadStore<ChangesDiffState> {
    constructor();
    load(sessionId: SessionId, seq: number, index: number): Promise<void>;
}
