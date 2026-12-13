import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { UiWorkspace } from "./navigation.js";
export interface WorkspaceShortcutState {
    readonly searchRequest: number;
    readonly addRequested: boolean;
    readonly directoryBusy: boolean;
    readonly renameTarget: {
        readonly sessionId: SessionId;
        readonly currentTitle: string;
    } | null;
}
interface WorkspaceShortcutControls {
    state: SnapshotStore<WorkspaceShortcutState>;
    search: () => void;
    add: () => void;
    closeAdd: () => void;
    directoryBusy: (busy: boolean) => void;
    rename: (sessionId: SessionId, currentTitle: string) => void;
    closeRename: () => void;
}
export declare function createWorkspaceShortcutControls(): WorkspaceShortcutControls;
export declare function installWorkspaceShortcuts(ctx: Context, navigation: Pick<UiWorkspace, 'startSession' | 'forkSession'>, controls: ReturnType<typeof createWorkspaceShortcutControls>, archiveSession: (sessionId: SessionId) => void, reportForkFailure: (reason: 'unavailable' | 'failed') => void, markSession: (sessionId: SessionId, unread: boolean) => void): void;
export {};
