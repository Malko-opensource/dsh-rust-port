import type { ClientRemote, RemoteResult } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SearchMatch } from "./search-tree.js";
export interface WorkspaceSearchRequest {
    readonly query: string;
    readonly excludedPaths: readonly string[];
    readonly includeHidden: boolean;
    readonly respectGitignore: boolean;
}
export interface WorkspaceSearchAnswer {
    readonly matches: readonly SearchMatch[];
    readonly truncated: boolean;
    readonly incomplete: boolean;
}
export type SearchWorkspace = (sessionId: SessionId, request: WorkspaceSearchRequest, signal: AbortSignal) => Promise<RemoteResult<WorkspaceSearchAnswer>>;
export type WorkspaceFilesSearchRemote = {
    readonly workspaceFiles: Pick<ClientRemote['workspaceFiles'], 'search'>;
};
export declare function createSearch(remote: WorkspaceFilesSearchRemote): SearchWorkspace;
