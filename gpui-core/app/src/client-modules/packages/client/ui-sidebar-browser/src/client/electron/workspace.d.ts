import type { WorkspaceSource } from "../../../../../../../client-types/packages/api/workspace-controller/src/client/index.js";
export declare function browserWorkspace(source: WorkspaceSource, sessionId: string, signal: AbortSignal): Promise<string>;
