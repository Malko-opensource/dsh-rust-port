import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { RemoteSnapshotStream, type ClientRemote, type RemoteStreamCarrierFailure } from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type { WorkspaceFollowFrame, WorkspaceFollowIncrement } from "../../../../../../gateway/declarations/packages/api/workspace-controller/src/types.js";
import type { WorkspaceFollowSink } from "./model.js";
export { ClientWorkspaceModel } from "./model.js";
export type { WorkspaceFollowSink, WorkspaceListPhase, WorkspaceRemote, WorkspaceSnapshot, } from "./model.js";
export { WorkspaceArchiveError, WorkspaceController, WorkspaceCreateError } from "./service.js";
export type { IWorkspaces, WorkspaceSource } from "./service.js";
export type { SessionActivity, SessionActivityItem, SessionActivityKind, SessionActivityKindMap, WorkspaceId, WorkspaceView, } from "../../../../../../gateway/declarations/packages/api/workspace-controller/src/types.js";
type WorkspaceBaselineFrame = Extract<WorkspaceFollowFrame, {
    type: 'baseline';
}>;
export type WorkspaceStateStream = RemoteSnapshotStream<WorkspaceBaselineFrame, WorkspaceFollowIncrement>;
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        workspaces: import("./service.js").IWorkspaces;
    }
}
export declare const inject: string[];
export declare function apply(ctx: Context): void;
export interface WorkspaceStateStreamOptions {
    readonly accept: WorkspaceFollowSink;
    readonly carrierFailed?: (error: RemoteStreamCarrierFailure) => void;
    readonly failed: (error: unknown) => void;
}
export declare function createWorkspaceStateStream(remote: ClientRemote, options: WorkspaceStateStreamOptions): WorkspaceStateStream;
