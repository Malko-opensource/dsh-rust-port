import type {} from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import { Service, type Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import { TerminalView, type TerminalRemote } from "./model.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { TerminalShell, WebTerminalId, WebTerminalInfo } from "../../../../../../gateway/declarations/packages/api/terminal-controller/src/types.js";
import { type TerminalRosterListener } from "../../../../../../client-modules/packages/api/terminal-controller/src/client/roster.js";
export type { TerminalView, TerminalViewState, TerminalViewIssue, TerminalRenderFrame, TerminalRemote } from "./model.js";
export type { TerminalRosterListener } from "../../../../../../client-modules/packages/api/terminal-controller/src/client/roster.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        webTerminals: ClientTerminals;
    }
}
export interface TerminalLaunchShells {
    readonly shells: readonly TerminalShell[];
    readonly selectedShell: string | undefined;
}
export interface TerminalCloseFailure {
    readonly id: WebTerminalId;
    readonly title: string;
    readonly message: string;
}
export declare class ClientTerminals extends Service {
    private readonly remote;
    readonly closeFailures: SnapshotStore<readonly TerminalCloseFailure[]>;
    private readonly requests;
    private readonly closing;
    private readonly closed;
    private disposed;
    private readonly views;
    private readonly inventories;
    private readonly bindings;
    private readonly holds;
    private readonly releasing;
    private readonly rosters;
    private readonly adopted;
    private openTabs;
    constructor(ctx: Context, remote: TerminalRemote);
    view(sessionId: SessionId, key: string, contentId: string, terminalId?: WebTerminalId, shellPath?: string): TerminalView;
    watch(sessionId: SessionId, listener: TerminalRosterListener): () => void;
    boundTerminal(sessionId: SessionId, contentId: string): WebTerminalId | undefined;
    bind(sessionId: SessionId, contentId: string, id: WebTerminalId): void;
    isRepresented(sessionId: SessionId, id: WebTerminalId): boolean;
    private inventory;
    launchShells(sessionId: SessionId, signal: AbortSignal): Promise<TerminalLaunchShells>;
    selectShell(path: string): void;
    close(sessionId: SessionId, key: string, contentId: string, terminalId?: WebTerminalId): void;
    retainTabs(tabs: readonly {
        sessionId: SessionId;
        tabId: string;
        contentId: string;
    }[]): void;
    private hold;
    private reconcileHolds;
    private release;
    recover(sessionId: SessionId, refresh?: boolean): Promise<WebTerminalInfo[]>;
    retryClose(id: WebTerminalId): void;
    private cleanup;
}
export declare const inject: string[];
export declare function apply(ctx: Context): void;
