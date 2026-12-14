import type {} from "../../../../../../gateway/declarations/packages/client/ui-session-status/src/__generated_remote_client__.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { TypertClientRemote } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SessionReadState } from "../../../../../../gateway/declarations/packages/client/ui-session-status/src/types.js";
export interface SessionReadSnapshot {
    readonly items: Readonly<Record<SessionId, SessionReadState>>;
    readonly ready: boolean;
}
export declare class SessionReadModel {
    private readonly remote;
    readonly state: SnapshotStore<SessionReadSnapshot>;
    constructor(remote: Pick<TypertClientRemote['sessionStatus'], 'mark'>);
    replace(items: readonly SessionReadState[]): void;
    accept(item: SessionReadState): void;
    disconnected(): void;
    mark(sessionId: SessionId, unread: boolean): Promise<void>;
    acknowledge(sessionId: SessionId, throughTurn: number, clearManual: boolean): Promise<void>;
    private send;
}
