import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { WorkspaceFilesRemote } from "./remote.js";
import type { WorkspaceFileNotice } from "./types.js";
declare class Follower implements AsyncIterable<WorkspaceFileNotice> {
    private readonly leave;
    private readonly pending;
    private readonly started;
    private wake;
    private ended;
    private hostKey;
    readonly ready: Promise<boolean>;
    constructor(leave: () => void);
    bind(absolutePath: string): void;
    start(): void;
    push(notice: WorkspaceFileNotice, key: string): void;
    end(): void;
    dispose(): void;
    [Symbol.asyncIterator](): AsyncIterator<WorkspaceFileNotice>;
}
export declare class ChangeFeed {
    private readonly remote;
    private readonly sessions;
    private readonly closing;
    constructor(remote: WorkspaceFilesRemote);
    follow(sessionId: SessionId, path: string, signal: AbortSignal): Follower;
    settle(): Promise<void>;
    private feedOf;
}
export {};
