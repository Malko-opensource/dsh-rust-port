/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../client-types/packages/client/ui-context-menu/src/client/index.js";
import type {} from "../../../../../../../client-types/packages/client/ui-sidebar/src/client/index.js";
import type {} from "../../../../../../../client-types/packages/client/ui-layout/src/client/index.js";
import type {} from "./toast.js";
import type { FactoryComponentPropsOf, HostObservable, InjectFace, PropsHooks, PropsLocale, PropsRenderFactories, PropsRenderSlots, PropsRuntime, PropsStore, SlotHookFactory } from "../../../../ui-slots/src/client/index.js";
import type { EmptyWorkspaceOwnerProps } from "../../../../ui-conversation/src/client/contract/slots.js";
import type { SessionSearchResultItem } from "../../../../../../../client-types/packages/api/session-controller/src/client/sessions/manager.js";
import type { RemoteHostFacts } from "../../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SessionActivity, WorkspaceId, WorkspaceView } from "../../../../../../../client-types/packages/api/workspace-controller/src/client/index.js";
import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ShortcutCatalogEntry } from "../../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { WorkspaceShortcutState } from "../../../../../../../client-types/packages/client/ui-workspace/src/client/shortcuts.js";
import type { StartSessionOptions } from "../../../../../../../client-types/packages/client/ui-workspace/src/client/navigation.js";
import type { createWorkspaceViewStore } from "../../../../../../../client-types/packages/client/ui-workspace/src/client/stores.js";
declare module "../../../../../../../client-types/packages/client/ui-context-menu/src/client/index.js" {
    interface ContextMenuTargetMap {
        workspace: {
            readonly workspaceId: WorkspaceId;
            readonly path: string;
            readonly displayTitle: string;
        };
    }
}
export type WorkspaceActionRequest = {
    readonly action: 'rename' | 'delete';
    readonly workspaceId: WorkspaceId;
    readonly displayTitle: string;
    readonly storedTitle: string;
};
export interface DirectoryFlowOwnerProps {
    open: boolean;
    busy: boolean;
    onPicked: (path: string) => void;
    onCancel: () => void;
    onError: (message: string) => void;
}
export interface SessionRowOwnerProps {
    sessionId: SessionId;
    displayTitle: string;
}
export type SessionDragType = 'application/x-dsh-session';
export type MenuOpenState = readonly [open: boolean, setOpen: (open: boolean) => void];
export type UseMenuOpenState = () => MenuOpenState;
export declare const menuOpenStateFactory: SlotHookFactory<'sidebar.workspaces.session.menu.item', UseMenuOpenState>;
export interface SessionRowScheduleOwnerProps {
    readonly sessionId: SessionId;
}
export interface SessionRowTrailingOwnerProps {
    readonly sessionId: SessionId;
}
declare module "../../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'conversation.hero.workspace.directoryFlow': {
            kind: 'single';
            scope: 'root';
            owner: DirectoryFlowOwnerProps;
        };
        'sidebar.workspaces.directoryFlow': {
            kind: 'single';
            scope: 'root';
            owner: DirectoryFlowOwnerProps;
        };
        'workspace.picker.directoryFlow': {
            kind: 'single';
            scope: 'root';
            owner: DirectoryFlowOwnerProps;
        };
        'sidebar.session.row.leading': {
            kind: 'list';
            scope: 'root';
            inline: true;
            owner: SessionRowScheduleOwnerProps;
        };
        'sidebar.session.row.trailing': {
            kind: 'list';
            scope: 'root';
            inline: true;
            owner: SessionRowTrailingOwnerProps;
        };
        'sidebar.session.row.hover': {
            kind: 'list';
            scope: 'root';
            owner: SessionRowScheduleOwnerProps;
        };
        'sidebar.workspaces.session.menu.item': {
            kind: 'list';
            scope: 'root';
            owner: SessionRowOwnerProps;
            hookContext: MenuOpenState;
            inject: {
                hooks: {
                    menuOpenState: SlotHookFactory<'sidebar.workspaces.session.menu.item', UseMenuOpenState>;
                    shortcuts: HostObservable<readonly ShortcutCatalogEntry[]>;
                };
            };
        };
        'sidebar.workspaces.session.row.action': {
            kind: 'list';
            scope: 'root';
            owner: SessionRowOwnerProps;
        };
    }
    interface SlotFactoryMap {
        'workspace.picker': {
            scope: 'root';
            props: WorkspacePickerInput;
            inject: WorkspacePickerInjected;
            locale: 'workspace';
            children: {
                'workspace.picker.directoryFlow': {
                    kind: 'single';
                    scope: 'root';
                };
            };
        };
    }
}
export type DirectoryFlowSlotName = 'conversation.hero.workspace.directoryFlow' | 'sidebar.workspaces.directoryFlow' | 'workspace.picker.directoryFlow';
export type DirectoryPickingInjected = {
    hooks: {
        directoryFlow: HostObservable<boolean>;
    };
};
export type DirectoryPickingHooks = PropsHooks<DirectoryPickingInjected['hooks']>;
export type WorkspaceBrowserInjected = {
    settleWorkspaceAction: () => void;
    hooks: DirectoryPickingInjected['hooks'] & {
        workspaceActionRequest: HostObservable<WorkspaceActionRequest | null>;
        contextMenuOpener: HostObservable<string | null>;
        hostInfo: HostObservable<RemoteHostFacts>;
        workspaceShortcuts: HostObservable<WorkspaceShortcutState>;
        shortcuts: HostObservable<readonly ShortcutCatalogEntry[]>;
    };
    requestSearch: () => void;
    requestAddWorkspace: () => void;
    closeAddWorkspace: () => void;
    setDirectoryBusy: (busy: boolean) => void;
    startSession: (workspaceId?: WorkspaceId, options?: StartSessionOptions) => void;
    open: (sessionId: SessionId) => void;
    searchSessions: (query: string, signal: AbortSignal) => Promise<{
        items: readonly SessionSearchResultItem[];
        hasMore: boolean;
    }>;
    searchResultLimit: number;
    requestSessionRename: (sessionId: SessionId, currentTitle: string) => void;
    notifyArchivedNotOpenable: () => void;
    renameWorkspace: (workspaceId: WorkspaceId, title: string) => Promise<void>;
    deleteWorkspace: (workspaceId: WorkspaceId) => Promise<void>;
    insertWorkspaceBefore: (workspaceId: WorkspaceId, beforeWorkspaceId?: WorkspaceId) => Promise<void>;
    unarchiveSession: (sessionId: SessionId) => Promise<void>;
    createWorkspace: (input: {
        path: string;
    }) => Promise<WorkspaceView>;
};
export type WorkspaceViewStoreHandle = ReturnType<typeof createWorkspaceViewStore>;
export type SessionMenuItemProps<Injected extends object = object> = PropsRuntime<'sidebar.workspaces.session.menu.item'> & PropsLocale<'workspace'> & InjectFace<Injected>;
export type SessionRowActionProps<Injected extends object = object> = PropsRuntime<'sidebar.workspaces.session.row.action'> & PropsLocale<'workspace'> & InjectFace<Injected>;
export type RowToast = {
    kind: 'archived';
    sessionId: SessionId;
    message?: string;
    tone?: 'success' | 'warning';
} | {
    kind: 'stoppedAndArchived';
    sessionId: SessionId;
    message?: string;
    tone?: 'success' | 'warning';
} | {
    kind: 'readingFailed';
} | {
    kind: 'sessionIdCopied';
} | {
    kind: 'sessionIdCopyFailed';
} | {
    kind: 'pinFailed';
} | {
    kind: 'unpinFailed';
} | {
    kind: 'archivedNotOpenable';
} | {
    kind: 'defaultWorkspaceFailed';
} | {
    kind: 'forkRequiresOpen';
    sessionId: SessionId;
} | {
    kind: 'shortcutForkFailed';
    reason: 'unavailable' | 'failed';
} | {
    kind: 'createFailed';
    message: string;
};
export type RowToastState = RowToast & {
    seq: number;
};
export interface PinSessionInjected {
    hooks: {
        pinned: HostObservable<ReadonlySet<SessionId>>;
        archived: HostObservable<ReadonlySet<SessionId>>;
    };
    pinSession: (sessionId: SessionId) => void;
    unpinSession: (sessionId: SessionId) => void;
}
export interface ArchiveSessionInjected {
    hooks: {
        archived: HostObservable<ReadonlySet<SessionId>>;
    };
    archiveSession: (sessionId: SessionId) => void;
    unarchiveSession: (sessionId: SessionId) => void;
}
export interface SessionArchiveConfirmRequest {
    sessionId: SessionId;
    displayTitle: string;
    activity: readonly SessionActivity[];
}
export interface SessionArchiveConfirmInjected {
    hooks: {
        archiveRequest: HostObservable<SessionArchiveConfirmRequest | null>;
    };
    settleSessionArchive: () => void;
    stopAndArchiveSession: (sessionId: SessionId) => Promise<void>;
}
export interface ForkSessionInjected {
    forkSession: (sessionId: SessionId) => void;
}
export interface RenameSessionInjected {
    requestSessionRename: (sessionId: SessionId, currentTitle: string) => void;
}
export interface SessionIdInjected {
    copySessionId: (sessionId: SessionId) => Promise<void>;
}
export interface SessionRenameTarget {
    sessionId: SessionId;
    currentTitle: string;
}
export interface SessionRenameDialogInjected {
    hooks: {
        renameRequest: HostObservable<SessionRenameTarget | null>;
    };
    settleSessionRename: () => void;
    renameSession: (sessionId: SessionId, title: string) => Promise<void>;
}
export interface RowToastInjected {
    hooks: {
        toast: HostObservable<RowToastState | null>;
    };
    dismissToast: () => void;
}
export interface RowToastActions {
    undoArchive: (sessionId: SessionId) => void;
    showArchived: () => void;
    openForkSource: (sessionId: SessionId) => void;
}
export type SessionRenameDialogProps = PropsRuntime<'shell.overlay'> & PropsLocale<'workspace'> & Omit<SessionRenameDialogInjected, 'hooks'> & PropsHooks<SessionRenameDialogInjected['hooks']>;
export type SessionArchiveConfirmProps = PropsRuntime<'shell.overlay'> & PropsLocale<'workspace'> & Omit<SessionArchiveConfirmInjected, 'hooks'> & PropsHooks<SessionArchiveConfirmInjected['hooks']>;
export type RowToastProps = PropsRuntime<'shell.overlay'> & PropsRenderSlots<'workspace.toast'> & Pick<RowToastInjected, 'dismissToast'> & PropsHooks<RowToastInjected['hooks']>;
export type WorkspaceBrowserProps = PropsRuntime<'sidebar.workspaces'> & PropsRenderFactories & PropsRenderSlots<'sidebar.workspaces.directoryFlow' | 'sidebar.workspaces.session.row.action' | 'sidebar.session.row.trailing' | 'sidebar.session.row.leading' | 'sidebar.session.row.hover'> & PropsStore<WorkspaceViewStoreHandle> & Omit<WorkspaceBrowserInjected, 'hooks'> & PropsHooks<WorkspaceBrowserInjected['hooks']> & PropsLocale<'workspace'>;
export type WorkspacePickerInjected = DirectoryPickingInjected & {
    createWorkspace: (input: {
        path: string;
    }) => Promise<WorkspaceView>;
};
export type WorkspacePickerProps = PropsRuntime<'conversation.hero.workspace'> & PropsRenderSlots<'conversation.hero.workspace.directoryFlow'> & Omit<WorkspacePickerInjected, 'hooks'> & PropsHooks<WorkspacePickerInjected['hooks']> & PropsLocale<'workspace'>;
export type WorkspacePickerInput = EmptyWorkspaceOwnerProps;
export type WorkspacePickerFactoryProps = FactoryComponentPropsOf<'workspace.picker'>;
