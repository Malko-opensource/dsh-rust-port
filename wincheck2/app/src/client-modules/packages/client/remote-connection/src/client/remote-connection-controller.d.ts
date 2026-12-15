import type {} from "../../../../../../gateway/declarations/packages/client/remote-connection/src/__generated_remote_client__.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { TypertClientRemote } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { RemoteConnectionStatus, RemoteLoginTicket } from "../../../../../../gateway/declarations/packages/client/remote-connection/src/types.js";
export type RemoteConnectionApi = TypertClientRemote['remoteConnection'];
export interface RemoteConnectionState {
    deployment: RemoteConnectionStatus | null;
    phase: 'loading' | 'ready' | 'creating' | 'pending' | 'cancelling' | 'used' | 'expired' | 'cancelled' | 'replaced' | 'error';
    ticket: RemoteLoginTicket | null;
    error: 'loadFailed' | 'createFailed' | 'cancelFailed' | 'statusFailed' | null;
    remainingSeconds: number;
    retainDetails: boolean;
}
export interface RemoteConnectionFace {
    create: () => void;
    cancel: () => void;
    reload: () => void;
    hooks: {
        remoteConnection: SnapshotStore<RemoteConnectionState>;
    };
}
export declare class RemoteConnectionController {
    private readonly remote;
    readonly store: SnapshotStore<RemoteConnectionState>;
    private readonly pending;
    private timer;
    private expiryTimer;
    private generation;
    private deadline;
    private live;
    constructor(remote: Pick<RemoteConnectionApi, 'status' | 'create' | 'cancel'>);
    inject(): RemoteConnectionFace;
    reconnect(): Promise<void>;
    load(): Promise<void>;
    create(): Promise<void>;
    cancel(): Promise<void>;
    dispose(): Promise<void>;
    private busy;
    private begin;
    private current;
    private track;
    private fail;
    private runCreate;
    private runCancel;
    private read;
    private remainingSeconds;
    private schedule;
}
