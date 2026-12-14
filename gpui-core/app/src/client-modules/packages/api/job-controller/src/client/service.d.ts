import { Service, type Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type ClientRemote } from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { JobId } from "../../../../../../gateway/declarations/packages/jobs/jobs/src/types.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { JobKillRequest, JobKillValue, JobFollowFrame, JobFollowRequest, JobListFrame, JobListRequest } from "../../../../../../gateway/declarations/packages/api/job-controller/src/types.js";
import type { ClientJobsModel, JobsSource } from "./model.js";
export interface JobRemote {
    list(request: JobListRequest, signal?: AbortSignal): AsyncIterable<JobListFrame>;
    follow(request: JobFollowRequest, signal?: AbortSignal): AsyncIterable<JobFollowFrame>;
    kill(request: JobKillRequest): Promise<RemoteResult<JobKillValue>>;
}
export interface JobsRemote {
    readonly $stream: ClientRemote['$stream'];
    readonly job: JobRemote;
}
export interface IJobs {
    readonly state: JobsSource;
    watchRows(sessionId: SessionId): () => void;
    observe(sessionId: SessionId | undefined, id: JobId): () => void;
    kill(sessionId: SessionId, id: JobId): Promise<RemoteResult<JobKillValue>>;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        jobs: IJobs;
    }
}
export declare class ClientJobs extends Service implements IJobs {
    private readonly remote;
    private readonly model;
    readonly state: JobsSource;
    private readonly rowsEntries;
    private readonly observations;
    constructor(ctx: Context, remote: JobsRemote, model: ClientJobsModel);
    kill(sessionId: SessionId, id: JobId): Promise<RemoteResult<JobKillValue>>;
    watchRows(sessionId: SessionId): () => void;
    observe(sessionId: SessionId | undefined, id: JobId): () => void;
    private acquire;
    private releaser;
    private startRows;
    private startObservation;
}
