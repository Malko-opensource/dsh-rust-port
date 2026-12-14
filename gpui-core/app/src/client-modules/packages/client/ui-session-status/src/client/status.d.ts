/// <reference types="react" preserve="true" />
import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type {} from "../../../../../../client-types/packages/client/ui-renderer/src/client/index.js";
import { Service, type Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { ISessions } from "../../../../api/session-controller/src/client/contract/sessions.js";
import type { HostObservable } from "../../../ui-slots/src/client/renderer.js";
import type { SnapshotSelectorHook } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SessionPendingInteraction } from "../../../../../../client-types/packages/client/ui-session/src/client/index.js";
export type {} from "../../../../../../client-types/packages/client/ui-session/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import { SessionReadModel } from "./model.js";
export interface SessionStatus {
    readonly running: boolean | undefined;
    readonly pendingInteraction: SessionPendingInteraction | undefined;
    readonly completionUnread: boolean;
    readonly completionFailed: boolean;
}
export type SessionStatusSnapshot = ReadonlyMap<SessionId, SessionStatus>;
export type UseSessionStatus = SnapshotSelectorHook<SessionStatusSnapshot>;
declare module "../../../ui-slots/src/client/index.js" {
    interface GlobalStandardProps {
        useSessionStatus: UseSessionStatus;
    }
}
declare module "../../../../../../client-types/packages/client/ui-session/src/client/index.js" {
    interface UiSessionService {
        readonly sessionStatus: UiSessionStatus;
    }
}
export declare class UiSessionStatus extends Service implements HostObservable<SessionStatusSnapshot> {
    private readonly sessions;
    private readonly pendingInteractions;
    private readonly running;
    private statusSnapshot;
    private viewedBinding;
    private viewedOpenState;
    private releaseViewed;
    private readonly statusListeners;
    readonly reading: SessionReadModel;
    readonly readingReady: HostObservable<boolean>;
    constructor(ctx: Context, sessions: Pick<ISessions, 'list' | 'binding'>, pendingInteractions: HostObservable<ReadonlyMap<SessionId, SessionPendingInteraction>>);
    readonly getSnapshot: () => SessionStatusSnapshot;
    readonly subscribe: (listener: () => void) => () => void;
    mark(sessionId: SessionId, unread: boolean): Promise<void>;
    private observeRunning;
    private reconcileStatus;
    private followMainView;
    private publishStatus;
}
