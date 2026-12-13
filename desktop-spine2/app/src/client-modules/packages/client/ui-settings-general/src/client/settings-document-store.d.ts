import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { SettingsDescribeFace } from "../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
export interface SettingsDocumentState {
    status: 'idle' | 'loading' | 'ready' | 'unavailable';
    opening: boolean;
    error: string | null;
}
export declare class SettingsDocumentStore {
    private readonly ctx;
    private readonly describeFace;
    readonly store: SnapshotStore<SettingsDocumentState>;
    private following;
    constructor(ctx: ClientContext, describeFace: SettingsDescribeFace);
    load(): Promise<void>;
    open(): Promise<void>;
    dispose(): void;
    private derive;
}
