/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-modules/packages/client/ui-session-status/src/client/status.js";
import type {} from "../../../../../../gateway/declarations/vendor/cordis/src/events.js";
import type {} from "../../../ui-context-menu/src/client/index.js";
import type {} from "../../../../../../client-modules/packages/client/product-analytics/src/client/index.js";
import type {} from "../../../../api/session-controller/src/client/index.js";
import type {} from "../../../locale/src/client/index.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-layout/src/client/index.js";
import type {} from "../../../ui-session/src/client/index.js";
export {};
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SyncedConfig } from "../../../../../../gateway/declarations/packages/client/config/src/types.js";
import type { WorkspaceNavigationConfig } from "../types.js";
import type { WorkspaceId, WorkspaceSnapshot } from "../../../../api/workspace-controller/src/client/index.js";
import type { RemoteEndpoint } from "../../../../api/remote-access/src/client/mount.js";
import type { SnapshotSelectorHook } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import { type WorkspaceKey } from "../../../../../../ported/packages/client/ui-workspace/src/client/locales.ts";
export type { StartSessionOptions, UiWorkspace } from "./navigation.js";
export type { DirectoryFlowOwnerProps, DirectoryFlowSlotName, DirectoryPickingHooks, DirectoryPickingInjected, MenuOpenState, RowToast, SessionDragType, SessionRenameTarget, SessionRowOwnerProps, UseMenuOpenState, WorkspaceBrowserInjected, SessionRowScheduleOwnerProps, WorkspaceBrowserProps, WorkspacePickerInjected, WorkspacePickerInput, WorkspacePickerProps, } from "../../../../../../client-modules/packages/client/ui-workspace/src/client/contract/slots.js";
export type { WorkspaceKey } from "../../../../../../ported/packages/client/ui-workspace/src/client/locales.ts";
export interface ArchiveNotice {
    readonly text: string;
    readonly tone: 'success' | 'warning';
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Events {
        'workspace/archive-notice'(sessionId: SessionId, next: () => Promise<ArchiveNotice | undefined>): Promise<ArchiveNotice | undefined>;
        'workspace/archive-followup-failed'(sessionId: SessionId, text: string): void;
        'workspace/archive-followup-settled'(sessionId: SessionId): void;
    }
}
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface GlobalStandardProps {
        useWorkspaces: SnapshotSelectorHook<WorkspaceSnapshot>;
        useWorkspaceAccess: (workspaceId: WorkspaceId, action: RemoteEndpoint) => boolean;
    }
    interface LocaleNamespaceMap {
        workspace: WorkspaceKey;
    }
}
declare module "../../../../api/session-controller/src/client/index.js" {
    interface SessionReferenceSourceMap {
        workspaceOperation: unknown;
        recentViews: unknown;
    }
}
export declare const inject: string[];
export declare function apply(ctx: Context, config: SyncedConfig<WorkspaceNavigationConfig>): void;
