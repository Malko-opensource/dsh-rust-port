import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export const SUBAGENT_MODEL_SELECTION_NS = 'subagent-model-selection-settings';
export function subagentModelKey(route) {
    return `${route.provider}\0${route.model}`;
}
export function subagentModelCandidates(groups, stored, selected) {
    const storedByKey = new Map(stored.map(route => [subagentModelKey(route), route]));
    const candidates = groups.flatMap(group => group.models.map((model) => {
        const route = { provider: group.id, model: model.id };
        const key = subagentModelKey(route);
        storedByKey.delete(key);
        return {
            ...route,
            key,
            providerName: group.name,
            modelName: model.name,
            available: true,
            selected: selected.has(key),
        };
    }));
    for (const route of storedByKey.values()) {
        const key = subagentModelKey(route);
        candidates.push({
            ...route,
            key,
            providerName: route.provider,
            modelName: route.model,
            available: false,
            selected: selected.has(key),
        });
    }
    return candidates;
}
function sameDefault(left, right) {
    return left === undefined || right === undefined
        ? left === right
        : subagentModelKey(left) === subagentModelKey(right);
}
function sameRoutes(left, right) {
    if (left.length !== right.length)
        return false;
    const rightKeys = new Set(right.map(subagentModelKey));
    return left.every(route => rightKeys.has(subagentModelKey(route)));
}
export class SubagentModelSelectionCardController {
    scope;
    ctx;
    catalogGroups = [];
    catalogPartial = false;
    catalogStatus = 'idle';
    draftEnabled;
    draftRoutes;
    draftDefault;
    draftRevision;
    saving = false;
    failed = false;
    conflicted = false;
    disposed = false;
    saveGeneration = 0;
    catalogGeneration = 0;
    store;
    unsubscribe;
    constructor(scope, ctx) {
        this.scope = scope;
        this.ctx = ctx;
        this.store = createSnapshotStore(this.projection());
        this.unsubscribe = scope.subscribe(() => {
            if (!this.saving && this.draftRoutes !== undefined
                && this.scope.getSnapshot().revision !== this.draftRevision) {
                if (this.matchesHost())
                    this.clearDraft();
                else
                    this.conflicted = true;
            }
            if (this.catalogWanted())
                void this.loadCatalog();
            this.publish();
        });
        if (this.catalogWanted())
            void this.loadCatalog();
    }
    dispose() {
        this.disposed = true;
        this.saveGeneration += 1;
        this.catalogGeneration += 1;
        this.unsubscribe();
    }
    inject() {
        return {
            hooks: { subagentModelSelectionCard: this.store },
            toggleEnabled: () => { this.toggleEnabled(); },
            toggleModel: (key) => { this.toggleModel(key); },
            selectDefault: (key) => { this.selectDefault(key); },
            retryCatalog: () => { void this.loadCatalog(); },
            save: () => { void this.save(); },
            discard: () => { this.discard(); },
        };
    }
    currentRoutes() {
        return this.scope.getSnapshot().value?.allowedModels.map(route => ({ ...route })) ?? [];
    }
    currentDefault() {
        const route = this.scope.getSnapshot().value?.defaultModel;
        return route === undefined ? undefined : { provider: route.provider, model: route.model };
    }
    desiredDefault() {
        return this.draftRoutes === undefined ? this.currentDefault() : this.draftDefault;
    }
    matchesHost() {
        return this.currentEnabled() === this.enabled()
            && sameRoutes(this.currentRoutes(), this.desiredRoutes())
            && sameDefault(this.currentDefault(), this.desiredDefault());
    }
    catalogWanted() {
        return this.catalogStatus === 'idle' && this.scope.getSnapshot().status === 'ready';
    }
    currentEnabled() {
        return this.scope.getSnapshot().value?.enabled ?? false;
    }
    selected() {
        return new Set(this.draftRoutes?.keys() ?? this.currentRoutes().map(subagentModelKey));
    }
    enabled() {
        return this.draftEnabled ?? this.currentEnabled();
    }
    beginDraft() {
        if (this.draftRoutes === undefined) {
            const snapshot = this.scope.getSnapshot();
            this.draftEnabled = snapshot.value?.enabled ?? false;
            this.draftRoutes = new Map(snapshot.value?.allowedModels.map(route => [subagentModelKey(route), { ...route }]) ?? []);
            this.draftDefault = this.currentDefault();
            this.draftRevision = snapshot.revision;
        }
        return this.draftRoutes;
    }
    toggleEnabled() {
        const snapshot = this.scope.getSnapshot();
        if (this.disposed || snapshot.status !== 'ready' || !snapshot.writable || this.saving)
            return;
        this.beginDraft();
        this.draftEnabled = !this.draftEnabled;
        this.failed = false;
        this.publish();
    }
    selectDefault(key) {
        const snapshot = this.scope.getSnapshot();
        if (this.disposed || snapshot.status !== 'ready' || !snapshot.writable || this.saving)
            return;
        const candidate = key === undefined ? undefined : this.defaultCandidates().find(candidate => candidate.key === key);
        if (key !== undefined && candidate === undefined)
            return;
        this.beginDraft();
        this.draftDefault = candidate === undefined ? undefined : { provider: candidate.provider, model: candidate.model };
        this.failed = false;
        this.publish();
    }
    toggleModel(key) {
        if (!this.enabled() || this.saving || !this.scope.getSnapshot().writable)
            return;
        const candidate = this.candidates().find(candidate => candidate.key === key);
        if (candidate === undefined)
            return;
        const routes = this.beginDraft();
        if (routes.has(key))
            routes.delete(key);
        else
            routes.set(key, { provider: candidate.provider, model: candidate.model });
        this.failed = false;
        this.publish();
    }
    clearDraft() {
        this.draftEnabled = undefined;
        this.draftRoutes = undefined;
        this.draftDefault = undefined;
        this.draftRevision = undefined;
        this.failed = false;
        this.conflicted = false;
    }
    discard() {
        if (this.saving)
            return;
        this.clearDraft();
        this.publish();
    }
    candidates() {
        const retained = new Map(this.currentRoutes().map(route => [subagentModelKey(route), route]));
        for (const [key, route] of this.draftRoutes ?? [])
            retained.set(key, route);
        return subagentModelCandidates(this.catalogGroups, [...retained.values()], this.selected());
    }
    defaultCandidates() {
        const retained = new Map();
        for (const route of [this.currentDefault(), this.desiredDefault()]) {
            if (route !== undefined)
                retained.set(subagentModelKey(route), route);
        }
        const desired = this.desiredDefault();
        return subagentModelCandidates(this.catalogGroups, [...retained.values()], new Set(desired === undefined ? [] : [subagentModelKey(desired)]));
    }
    desiredRoutes() {
        return [...this.draftRoutes?.values() ?? this.currentRoutes()].map(route => ({ ...route }));
    }
    async save() {
        const snapshot = this.scope.getSnapshot();
        const desiredEnabled = this.enabled();
        const desired = this.desiredRoutes();
        const desiredDefault = this.desiredDefault();
        if (this.disposed || snapshot.status !== 'ready' || !snapshot.writable || this.saving
            || this.matchesHost() || (desiredEnabled && desired.length === 0))
            return;
        if (this.draftRoutes !== undefined && snapshot.revision !== this.draftRevision) {
            this.conflicted = true;
            this.publish();
            return;
        }
        const generation = this.saveGeneration;
        this.saving = true;
        this.failed = false;
        this.conflicted = false;
        this.publish();
        await this.scope.mutate([
            { op: 'set', path: ['enabled'], value: desiredEnabled },
            {
                op: 'set',
                path: ['allowedModels'],
                value: desired.map(route => ({ provider: route.provider, model: route.model })),
            },
            ...sameDefault(this.currentDefault(), desiredDefault)
                ? []
                : [desiredDefault === undefined
                        ? { op: 'unset', path: ['defaultModel'] }
                        : { op: 'set', path: ['defaultModel'], value: { ...desiredDefault } }],
        ], this.draftRevision);
        if (generation !== this.saveGeneration)
            return;
        const landed = this.matchesHost();
        this.saving = false;
        this.failed = !landed;
        if (landed)
            this.clearDraft();
        this.publish();
    }
    refreshCatalog() {
        if (this.disposed)
            return;
        this.catalogGeneration += 1;
        this.catalogStatus = 'idle';
        this.catalogPartial = false;
        if (this.catalogWanted())
            void this.loadCatalog();
        else
            this.publish();
    }
    resetConnection() {
        if (this.disposed)
            return;
        this.saveGeneration += 1;
        this.saving = false;
        this.clearDraft();
        this.catalogGroups = [];
        this.refreshCatalog();
    }
    async loadCatalog() {
        if (this.disposed || this.catalogStatus === 'loading')
            return;
        const generation = this.catalogGeneration;
        this.catalogStatus = 'loading';
        this.catalogPartial = false;
        this.publish();
        const response = await this.ctx.remote.session.modelCatalog();
        if (generation !== this.catalogGeneration)
            return;
        if (response.ok) {
            this.catalogGroups = response.value.groups;
            this.catalogPartial = response.value.failures.length > 0;
            this.catalogStatus = 'ready';
        }
        else {
            this.catalogStatus = 'error';
        }
        this.publish();
    }
    projection() {
        const snapshot = this.scope.getSnapshot();
        const desired = this.desiredRoutes();
        const desiredDefault = this.desiredDefault();
        const enabled = this.enabled();
        return {
            available: snapshot.status === 'ready',
            writable: snapshot.writable,
            dirty: !this.matchesHost(),
            invalid: enabled && desired.length === 0,
            saving: this.saving,
            failed: this.failed,
            enabled,
            candidates: this.candidates(),
            defaultCandidates: this.defaultCandidates(),
            defaultKey: desiredDefault === undefined ? undefined : subagentModelKey(desiredDefault),
            catalogStatus: this.catalogStatus,
            catalogPartial: this.catalogPartial,
            conflicted: this.conflicted,
        };
    }
    publish() {
        this.store.set(this.projection());
    }
}
