import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { AgentPresetRow } from "../../../../../../gateway/declarations/packages/preset/agent-preset-registry/src/types.js";
export interface PresetView {
    id: string;
    title: string;
    content: string;
}
export interface AgentPresetSectionState {
    status: 'idle' | 'loading' | 'ready' | 'error';
    error: string | null;
    saving: boolean;
    rows: readonly AgentPresetRow[];
    view: PresetView | null;
}
export declare class AgentPresetSectionController {
    private readonly ctx;
    readonly store: SnapshotStore<AgentPresetSectionState>;
    private loading;
    private pendingSave;
    private viewRequest;
    constructor(ctx: Context);
    private set;
    load(): Promise<void>;
    private readRoster;
    view(id: string): Promise<void>;
    closeView(): void;
    makeDefault(id: string, sync?: (id: string) => Promise<string | undefined>): Promise<void>;
    reconcileCodingTools(shouldReset: () => boolean): Promise<void>;
    private save;
}
