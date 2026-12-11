import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { CustomServerView } from "../../../../../../gateway/declarations/packages/experimental/client-ui-connectors/src/types.js";
import type { ServerDraft } from "../../../../../../client-types/packages/experimental/client-ui-connectors/src/server-form.js";
export type CustomServer = CustomServerView;
export type ProbeState = {
    readonly status: 'running';
} | {
    readonly status: 'passed';
    readonly tools: number;
    readonly truncated: boolean;
} | {
    readonly status: 'failed';
    readonly message: string;
};
export interface CustomServersFailure {
    readonly kind: 'conflict' | 'refused';
    readonly message: string;
}
export interface CustomServersState {
    readonly status: 'idle' | 'loading' | 'ready' | 'error' | 'unavailable';
    readonly revision: string;
    readonly servers: readonly CustomServer[];
    readonly saving: boolean;
    readonly failure: CustomServersFailure | undefined;
    readonly probes: Readonly<Record<string, ProbeState>>;
}
export interface CustomServersFace {
    hooks: {
        customServers: SnapshotStore<CustomServersState>;
    };
    ensure: () => void;
    retry: () => void;
    save: (draft: ServerDraft, id?: string) => Promise<boolean>;
    remove: (id: string) => void;
    setEnabled: (id: string, enabled: boolean) => void;
    probe: (name: string) => void;
    dismissFailure: () => void;
}
export declare class CustomServersController {
    private readonly ctx;
    readonly store: SnapshotStore<CustomServersState>;
    private stream;
    private following;
    private disposed;
    private readonly probing;
    constructor(ctx: ClientContext);
    dispose(): Promise<void>;
    face(): CustomServersFace;
    private state;
    private follow;
    private observe;
    private save;
    private change;
    private probe;
    private patchProbe;
    private patch;
}
