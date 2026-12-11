import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { presetOptions, readRoster } from "./settings-store.js";
const INITIAL = {
    options: [], current: '', error: null, busy: false, introduce: false,
};
const UNCHANGED = { kind: 'unchanged' };
export class AgentPresetSeatController {
    ctx;
    currentSession;
    staged;
    store = createSnapshotStore(INITIAL);
    fallback = '';
    loadGeneration = 0;
    pendingSelection;
    constructor(ctx, currentSession, staged = { id: undefined, introduce: false }) {
        this.ctx = ctx;
        this.currentSession = currentSession;
        this.staged = staged;
    }
    set(patch) {
        this.store.set({ ...this.store.getSnapshot(), ...patch });
    }
    clearStage() {
        this.staged.id = undefined;
        this.staged.introduce = false;
    }
    async load() {
        const generation = ++this.loadGeneration;
        const roster = await readRoster(this.ctx);
        if (generation !== this.loadGeneration)
            return;
        const error = this.store.getSnapshot().error;
        if (!roster.ok) {
            if (typeof error !== 'object' || error === null)
                this.set({ error: roster.error });
            return;
        }
        const { presets } = roster.value;
        this.fallback = presets.find(preset => preset.isDefault)?.id ?? presets[0]?.id ?? '';
        const session = this.currentSession();
        this.set({
            options: presetOptions(presets),
            current: this.staged.id ?? (session === undefined ? this.fallback : presetOf(session) ?? ''),
            error: typeof error === 'object' ? error : null,
            introduce: this.staged.introduce,
        });
        await this.apply();
    }
    async select(id) {
        if (this.store.getSnapshot().busy)
            return UNCHANGED;
        this.stage(id);
        return await this.apply();
    }
    stage(id, introduce = false) {
        this.staged.id = id;
        this.staged.introduce = introduce;
        this.set({ current: id, error: null, introduce });
    }
    dismissRefusal(refusal) {
        if (refusal !== null && typeof refusal === 'object' && this.store.getSnapshot().error === refusal) {
            this.set({ error: refusal.reason });
        }
    }
    blankSessionId() {
        const session = this.currentSession();
        return session?.blank === true ? session.id : undefined;
    }
    async syncBlankSession(expectedSessionId, id) {
        while (this.pendingSelection !== undefined)
            await this.pendingSelection;
        const session = this.currentSession();
        if (session === undefined || !session.blank || session.id !== expectedSessionId)
            return undefined;
        this.stage(id);
        const outcome = await this.apply();
        return outcome.kind === 'refused' ? outcome.reason : undefined;
    }
    introduced() {
        if (!this.store.getSnapshot().introduce)
            return;
        this.staged.introduce = false;
        this.set({ introduce: false });
    }
    async apply() {
        if (this.store.getSnapshot().busy)
            return UNCHANGED;
        const staged = this.staged.id;
        const session = this.currentSession();
        if (staged === undefined) {
            const current = session === undefined ? this.fallback : presetOf(session) ?? '';
            const shown = this.store.getSnapshot();
            if (current !== shown.current)
                this.set({ current });
            return UNCHANGED;
        }
        if (session === undefined)
            return { kind: 'staged' };
        if (!session.blank || presetOf(session) === staged) {
            this.clearStage();
            return UNCHANGED;
        }
        const completion = Promise.withResolvers();
        this.pendingSelection = completion.promise;
        this.clearStage();
        const refuse = (reason) => {
            this.set({
                error: { reason, preset: this.store.getSnapshot().options.find(option => option.id === staged) ?? { id: staged } },
                current: this.staged.id ?? presetOf(session) ?? '',
            });
            return { kind: 'refused', reason };
        };
        try {
            this.set({ busy: true, error: null });
            const result = await this.ctx.remote.agentPresets.select(session.id, staged);
            if (!result.ok) {
                const { error } = result;
                const refusal = 'reason' in error.details && typeof error.details.reason === 'string'
                    ? error.details.reason
                    : error.message;
                return refuse(refusal);
            }
            this.set({ current: this.staged.id ?? result.value });
            return result.value === staged ? { kind: 'applied' } : UNCHANGED;
        }
        catch (error) {
            return refuse(error instanceof Error ? error.message : String(error));
        }
        finally {
            this.pendingSelection = undefined;
            this.set({ busy: false });
            completion.resolve(undefined);
        }
    }
}
function presetOf(session) {
    const value = session?.projectionValues?.agentPreset;
    return typeof value === 'string' ? value : undefined;
}
