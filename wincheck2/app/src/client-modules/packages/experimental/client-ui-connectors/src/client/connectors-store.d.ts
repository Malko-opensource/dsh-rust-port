import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export type ConnectorStatus = 'missing' | 'installed' | 'enabled';
export interface ConnectorsState {
    readonly status: 'idle' | 'loading' | 'ready' | 'error';
    readonly connectors: Readonly<Record<string, ConnectorStatus>>;
    readonly busy: readonly string[];
    readonly failed: string | null;
}
export interface ConnectorsFace {
    hooks: {
        connectors: SnapshotStore<ConnectorsState>;
    };
    version: string | undefined;
    ensure: () => void;
    retry: () => void;
    setEnabled: (packageName: string, enabled: boolean) => void;
}
export declare class ConnectorsController {
    private readonly ctx;
    readonly store: SnapshotStore<ConnectorsState>;
    private read;
    private disposed;
    constructor(ctx: ClientContext);
    dispose(): void;
    face(version: string | undefined): ConnectorsFace;
    changed(): void;
    private load;
    private setEnabled;
    private patch;
}
