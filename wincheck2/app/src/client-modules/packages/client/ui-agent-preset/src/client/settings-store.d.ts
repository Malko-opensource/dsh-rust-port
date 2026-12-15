import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { AgentPresetRoster } from "../../../../../../gateway/declarations/packages/preset/agent-preset-registry/src/types.js";
export declare const AGENT_PRESET_SETTINGS_NS = "agent-preset-registry";
export declare function writeDefaultPreset(ctx: ClientContext, id: string, expectedRevision?: number): Promise<string | undefined>;
export interface AgentPresetOption {
    id: string;
    name?: string;
    description?: string;
}
export declare function requiresCodingTools(preset: AgentPresetOption | undefined): boolean;
export type RosterPreset = AgentPresetRoster['presets'][number];
export type RosterRead = {
    ok: true;
    value: AgentPresetRoster;
} | {
    ok: false;
    error: string;
};
export declare function readRoster(ctx: ClientContext): Promise<RosterRead>;
export declare function beginRosterRead<S extends {
    status: string;
    error: string | null;
}>(ctx: ClientContext, store: SnapshotStore<S>): Promise<AgentPresetRoster | undefined>;
export declare function presetOptions(presets: readonly {
    id: string;
    name?: string;
    description?: string;
    broken?: string;
}[]): AgentPresetOption[];
export interface AgentPresetSettingsState {
    status: 'idle' | 'loading' | 'ready' | 'unavailable' | 'error';
    error: string | null;
    options: readonly AgentPresetOption[];
}
export declare class AgentPresetSettingsController {
    private readonly ctx;
    readonly store: SnapshotStore<AgentPresetSettingsState>;
    constructor(ctx: ClientContext);
    private set;
    load(): Promise<void>;
}
