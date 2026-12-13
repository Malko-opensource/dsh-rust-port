import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { RemoteResult } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SessionOpenWorkspacePathRequest, SessionWorkspacePathApplication } from "../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
import type { OpenInAppOutcome } from "./outcome.js";
type Applications = readonly SessionWorkspacePathApplication[];
export type OpenInAppPathAction = 'open' | 'reveal';
export interface OpenInAppPathRemote {
    readonly session: {
        canOpenWorkspacePath(): Promise<RemoteResult<boolean>>;
        workspacePathApplications(request: {
            path: string;
        }, signal?: AbortSignal): Promise<RemoteResult<readonly SessionWorkspacePathApplication[]>>;
        openWorkspacePath(request: SessionOpenWorkspacePathRequest, signal?: AbortSignal): Promise<RemoteResult<unknown>>;
    };
}
export declare class OpenInAppPathController {
    private readonly remote;
    readonly desktop: SnapshotStore<boolean | null>;
    private readonly answers;
    readonly associations: ObservableSnapshot<ReadonlyMap<string, Applications>>;
    private loading;
    private readonly lifetime;
    private refresh;
    private readonly answeredBy;
    private readonly icons;
    private queries;
    constructor(remote: OpenInAppPathRemote);
    load(): Promise<void>;
    openPath(path: string, action: OpenInAppPathAction, application?: string): Promise<OpenInAppOutcome>;
    applications(path: string, signal: AbortSignal): Promise<Applications | null>;
    cachedApplications(path: string): Applications | undefined;
    refreshApplications(path: string): Promise<void>;
    dispose(): void;
    private record;
    private run;
}
export {};
