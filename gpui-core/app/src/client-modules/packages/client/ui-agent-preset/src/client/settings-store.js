import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { isBuiltInPreset } from "./locales.js";
export const AGENT_PRESET_SETTINGS_NS = 'agent-preset-registry';
export async function writeDefaultPreset(ctx, id, expectedRevision) {
    const response = await ctx.remote.settings.update(AGENT_PRESET_SETTINGS_NS, { selectedDefault: id }, expectedRevision);
    return response.ok ? undefined : response.error.message;
}
export function requiresCodingTools(preset) {
    return preset !== undefined && isBuiltInPreset(preset) && (preset.id === 'ptc' || preset.id === 'minimal');
}
const EMPTY_ROSTER = { presets: [] };
export async function readRoster(ctx) {
    const result = await ctx.remote.agentPresets.list();
    if (result.ok)
        return { ok: true, value: result.value };
    if (result.error.code === 'gateway/invocation-unavailable')
        return { ok: true, value: EMPTY_ROSTER };
    return { ok: false, error: result.error.message };
}
export async function beginRosterRead(ctx, store) {
    const before = store.getSnapshot();
    if (before.status === 'loading')
        return undefined;
    store.set({ ...before, status: 'loading', error: null });
    const roster = await readRoster(ctx);
    if (roster.ok)
        return roster.value;
    store.set({ ...store.getSnapshot(), status: 'error', error: roster.error });
    return undefined;
}
export function presetOptions(presets) {
    return presets.filter(preset => preset.broken === undefined).map(preset => ({
        id: preset.id,
        ...preset.name === undefined ? {} : { name: preset.name },
        ...preset.description === undefined ? {} : { description: preset.description },
    }));
}
const INITIAL = {
    status: 'idle',
    error: null,
    options: [],
};
export class AgentPresetSettingsController {
    ctx;
    store = createSnapshotStore(INITIAL);
    constructor(ctx) {
        this.ctx = ctx;
    }
    set(patch) {
        this.store.set({ ...this.store.getSnapshot(), ...patch });
    }
    async load() {
        const roster = await beginRosterRead(this.ctx, this.store);
        if (roster === undefined)
            return;
        const { presets } = roster;
        if (presets.length === 0) {
            this.set({ status: 'unavailable', options: [] });
            return;
        }
        this.set({
            status: 'ready',
            error: null,
            options: presetOptions(presets),
        });
    }
}
