import type { CommandDescriptor } from "../../../../../../gateway/declarations/packages/interaction/commands/src/types.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
export type { CommandDescriptor } from "../../../../../../gateway/declarations/packages/interaction/commands/src/types.js";
export type DirectoryStatus = 'cold' | 'pending' | 'ready' | 'failed';
export type FetchCommands = (sessionId: SessionId) => Promise<readonly CommandDescriptor[]>;
export declare class CommandDirectory {
    private readonly fetchCommands;
    private readonly entries;
    constructor(fetchCommands: FetchCommands);
    status(sessionId: SessionId): DirectoryStatus;
    resolve(sessionId: SessionId, name: string): CommandDescriptor | undefined;
    invalidateAll(): void;
    resetSession(sessionId: SessionId): void;
    resetConnected(): void;
    warm(sessionId: SessionId): void;
    refresh(sessionId: SessionId): Promise<void>;
    ensureReady(sessionId: SessionId, signal: AbortSignal): Promise<readonly CommandDescriptor[]>;
    private entry;
}
