import type { RemoteResult } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { WorkspaceFileBytes, WorkspaceFileRange, WorkspaceFileText } from "../../../../../../gateway/declarations/packages/api/workspace-files/src/types.js";
export interface WorkspaceFilesReadRemote {
    readonly workspaceFiles: {
        read(sessionId: SessionId, path: string, range: WorkspaceFileRange, signal?: AbortSignal): Promise<RemoteResult<WorkspaceFileText>>;
    };
}
export type ReadWorkspaceFilePage = (sessionId: SessionId, path: string, offset: number, signal: AbortSignal) => Promise<RemoteResult<WorkspaceFileText>>;
export interface SessionFile {
    readonly sessionId: SessionId;
    readonly path: string;
}
export declare function hostFileOf(address: string): SessionFile;
export declare function createReadPage(remote: WorkspaceFilesReadRemote): ReadWorkspaceFilePage;
export type DocumentFileBytes = WorkspaceFileBytes<Uint8Array<ArrayBuffer>>;
export type ReadDocumentBytes = (file: SessionFile, signal: AbortSignal) => Promise<RemoteResult<DocumentFileBytes>>;
