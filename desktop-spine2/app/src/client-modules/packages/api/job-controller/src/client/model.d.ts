import type { JobId } from "../../../../../../gateway/declarations/packages/jobs/jobs/src/types.js";
import type { JobView } from "../../../../../../gateway/declarations/packages/jobs/jobs/src/view.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { JobFollowFrame } from "../../../../../../gateway/declarations/packages/api/job-controller/src/types.js";
export interface ObservedJob {
    readonly jobId: JobId;
    readonly text: string;
    readonly gapBefore: boolean;
    readonly streaming: boolean;
    readonly error?: string;
}
export interface JobsSnapshot {
    readonly rows: Readonly<Record<string, readonly JobView[]>>;
    readonly observed: Readonly<Record<string, ObservedJob>>;
}
export interface JobsSource {
    getSnapshot(): JobsSnapshot;
    subscribe(listener: () => void): () => void;
}
export declare class ClientJobsModel implements JobsSource {
    private readonly rowsBySession;
    private readonly observedStates;
    private readonly listeners;
    private snapshotCache;
    private snapshotDirty;
    getSnapshot(): JobsSnapshot;
    subscribe(listener: () => void): () => void;
    rowsReplaced(sessionId: SessionId, jobs: readonly JobView[]): void;
    rowsDropped(sessionId: SessionId): void;
    cursorOf(id: JobId): number | undefined;
    observeOpened(id: JobId, frame: Extract<JobFollowFrame, {
        type: 'opened';
    }>): void;
    observeOutput(id: JobId, frame: Extract<JobFollowFrame, {
        type: 'output';
    }>): void;
    observeSettled(id: JobId): void;
    observeFailed(id: JobId, error: unknown): void;
    observeStopped(id: JobId): void;
    private changed;
}
