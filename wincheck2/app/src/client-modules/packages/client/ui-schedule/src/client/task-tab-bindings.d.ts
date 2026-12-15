import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ScheduleId } from "../../../../../../gateway/declarations/packages/schedule/schedule/src/client.js";
export interface TaskTabPage {
    readonly id: string;
    readonly kind: string;
    readonly contentId: string;
}
export interface TaskTabTarget {
    readonly sessionId: SessionId;
    readonly id: ScheduleId;
}
export type TaskTabLiveIds = (sessionId: SessionId) => readonly string[] | undefined;
export declare class TaskTabBindings {
    private readonly liveTabIds?;
    private readonly memory;
    constructor(liveTabIds?: TaskTabLiveIds | undefined);
    read(sessionId: SessionId, page: TaskTabPage): TaskTabTarget | undefined;
    dropMismatched(sessionId: SessionId, page: TaskTabPage): void;
    write(sessionId: SessionId, page: TaskTabPage, target: TaskTabTarget): void;
    forget(sessionId: SessionId, page: TaskTabPage): void;
    clear(): void;
    private document;
    private store;
}
