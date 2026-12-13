import type {} from "../../../../../../gateway/declarations/packages/api/terminal-controller/src/__generated_remote_client__.js";
import type { TerminalInventory } from "../../../../../../client-modules/packages/api/terminal-controller/src/client/inventory.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { type ClientRemote } from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { TerminalEnvironment, TerminalFrame, WebTerminalId, WebTerminalInfo } from "../../../../../../gateway/declarations/packages/api/terminal-controller/src/types.js";
export type TerminalRemote = ClientRemote['terminal'];
export type TerminalViewIssue = 'missingTerminal' | 'inputFull' | 'attachmentEnded' | 'invalidOutput' | 'terminalLimit';
declare module "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'terminal/view': {
            readonly issue: TerminalViewIssue;
        };
    }
}
export interface TerminalRenderFrame {
    readonly revision: number;
    readonly frame: Extract<TerminalFrame, {
        type: 'snapshot' | 'output';
    }>;
}
export interface TerminalViewState {
    readonly phase: 'idle' | 'loading' | 'creating' | 'connecting' | 'connected' | 'disconnected' | 'closing' | 'closed' | 'failed';
    readonly environment?: TerminalEnvironment | undefined;
    readonly title?: string | undefined;
    readonly info?: WebTerminalInfo | undefined;
    readonly writable: boolean;
    readonly render?: TerminalRenderFrame | undefined;
    readonly error?: string | undefined;
    readonly issue?: TerminalViewIssue | undefined;
}
export declare class TerminalView {
    private readonly sessionId;
    private readonly remote;
    private readonly gateway;
    private readonly inventory;
    readonly id: WebTerminalId;
    private createWhenMissing;
    private readonly shellPath?;
    private readonly retain?;
    readonly state: SnapshotStore<TerminalViewState>;
    private readonly lifetime;
    private stream;
    private mounted;
    private attachment;
    private pendingRender;
    private revision;
    private creation;
    private loading;
    private closing;
    private readonly detaching;
    constructor(sessionId: SessionId, remote: TerminalRemote, gateway: Pick<ClientRemote, '$stream'>, inventory: TerminalInventory, id: WebTerminalId, createWhenMissing?: boolean, shellPath?: string | undefined, retain?: ((signal: AbortSignal) => Promise<void>) | undefined);
    mount(): () => void;
    refresh(): Promise<void>;
    private stopped;
    private create;
    private adopt;
    connect(): void;
    acknowledge(revision: number): void;
    write(data: string, typed?: boolean): void;
    resize(cols: number, rows: number): void;
    private send;
    private flushInput;
    private failInput;
    rename(title: string): Promise<void>;
    close(): Promise<void>;
    dispose(): Promise<void>;
    private detach;
    private consume;
    private patch;
    private fail;
}
