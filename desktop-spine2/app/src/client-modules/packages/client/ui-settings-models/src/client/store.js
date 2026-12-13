import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export const PI_AI_ADAPTER_NS = 'llm-pi-ai';
export const PI_AI_PROFILE_PATH = ['providers', '\u0000probe'];
function fieldsOf(node) {
    return Object.keys(node?.dict ?? {}).toSorted().join('\n');
}
export function adapterNsOf(namespace, piAi, schema) {
    if (piAi === undefined || namespace.ns === piAi.ns)
        return namespace.ns;
    const profile = fieldsOf(schema.nodeAtPath(schema.rehydrate(piAi.schema), PI_AI_PROFILE_PATH));
    return profile.length > 0 && fieldsOf(schema.rehydrate(namespace.schema)) === profile ? piAi.ns : namespace.ns;
}
export function joinProviderDirectory(registered, directory) {
    const active = new Set(registered.map(provider => provider.id));
    const declared = new Set(directory.map(entry => entry.provider));
    const rows = directory.map(entry => ({
        provider: entry.provider,
        displayName: entry.displayName,
        settingsNs: entry.settingsNs,
        settingsPath: [...entry.settingsPath],
        active: active.has(entry.provider),
        ...entry.declared === undefined ? {} : { declared: entry.declared },
        ...entry.defaultBaseURL === undefined ? {} : { defaultBaseURL: entry.defaultBaseURL },
        ...entry.baseURLEnv === undefined ? {} : { baseURLEnv: entry.baseURLEnv },
        ...entry.nativeAuth === undefined ? {} : { nativeAuth: entry.nativeAuth },
        ...entry.error === undefined ? {} : { error: entry.error },
    }));
    for (const provider of registered) {
        if (declared.has(provider.id))
            continue;
        rows.push({
            provider: provider.id,
            displayName: provider.name,
            settingsNs: '',
            settingsPath: [],
            active: true,
        });
    }
    return rows.toSorted((left, right) => (left.provider === 'deepseek-account' ? 0 : left.provider === 'deepseek-official' ? 1 : 2)
        - (right.provider === 'deepseek-account' ? 0 : right.provider === 'deepseek-official' ? 1 : 2));
}
export function deriveKeyRef(provider) {
    return `${provider.toUpperCase().replace(/[^A-Z0-9]+/g, '_')}_API_KEY`;
}
export function protocolChoices(namespace, path, schema) {
    if (namespace === undefined)
        return [];
    const node = schema.nodeAtPath(schema.rehydrate(namespace.schema), [...path, 'api']);
    const list = node;
    if (list?.type !== 'union' || list.list === undefined)
        return [];
    return list.list.map(entry => entry.value).filter((value) => typeof value === 'string');
}
export function reasoningLevelChoices(namespace, path, schema) {
    if (namespace === undefined)
        return [];
    const node = schema.nodeAtPath(schema.rehydrate(namespace.schema), [...path, 'models', '0', 'reasoningEfforts']);
    const branches = node?.list ?? [];
    const keys = branches.find(branch => branch.type === 'dict')?.sKey;
    return (keys?.list ?? []).map(entry => entry.value).filter((value) => typeof value === 'string');
}
function apiKeyEnvOf(namespace, path, schema) {
    if (namespace === undefined)
        return undefined;
    const profile = schema.getPath(namespace.value, path);
    if (typeof profile !== 'object' || profile === null)
        return undefined;
    const ref = profile.apiKeyEnv;
    return typeof ref === 'string' && ref.length > 0 ? ref : undefined;
}
export class ModelsSettingsStore {
    ctx;
    schema;
    describeFace;
    store = createSnapshotStore({
        status: 'idle', error: null, credentialError: null, writable: false, rows: [], namespaces: new Map(),
    });
    generation = 0;
    pendingLoads = new Set();
    constructor(ctx, schema, describeFace) {
        this.ctx = ctx;
        this.schema = schema;
        this.describeFace = describeFace;
    }
    load() {
        const pending = Promise.withResolvers();
        this.pendingLoads.add(pending);
        const generation = ++this.generation;
        void this.read(generation).then(() => { this.settleLoads(generation, (load) => { load.resolve(); }); }, (error) => { this.settleLoads(generation, (load) => { load.reject(error); }); });
        return pending.promise;
    }
    async read(generation) {
        this.store.update((s) => { s.status = 'loading'; s.error = null; });
        const [registered, declared] = await Promise.all([
            this.ctx.remote.llm.listProviders(),
            this.ctx.remote.llm.listConfigurableProviders(),
            this.describeFace.ensure(),
        ]);
        if (generation !== this.generation)
            return;
        if (!registered.ok) {
            this.failLoad(registered.error.message);
            return;
        }
        if (!declared.ok) {
            this.failLoad(declared.error.message);
            return;
        }
        const mirrored = this.describeFace.getSnapshot();
        if (mirrored.view === undefined) {
            if (mirrored.error === null)
                throw new Error('settings describe settled with neither a view nor an error');
            this.failLoad(mirrored.error);
            return;
        }
        const providers = joinProviderDirectory(registered.value, declared.value);
        const writable = mirrored.view.writable;
        const views = mirrored.view.namespaces;
        const namespaces = new Map(views.map(view => [view.ns, view]));
        const rows = providers.map((entry) => {
            const namespace = namespaces.get(entry.settingsNs);
            const configured = namespace !== undefined
                && (entry.settingsPath.length === 0 || this.schema.getPath(namespace.value, entry.settingsPath) !== undefined);
            const removable = namespace !== undefined
                && entry.settingsPath.length > 0
                && this.schema.hasPath(namespace.user, entry.settingsPath)
                && !this.schema.hasPath(namespace.base, entry.settingsPath);
            return {
                entry,
                configured,
                removable,
                adapterNs: namespace === undefined ? entry.settingsNs : adapterNsOf(namespace, namespaces.get(PI_AI_ADAPTER_NS), this.schema),
                apiKeyEnv: entry.provider === 'deepseek-account' ? undefined : apiKeyEnvOf(namespace, entry.settingsPath, this.schema),
                credential: undefined,
            };
        });
        if (rows.some(row => row.entry.provider === 'deepseek-account')) {
            const catalog = await this.ctx.remote.session.modelCatalog();
            for (const row of rows) {
                if (row.entry.provider === 'deepseek-account')
                    row.accountAvailable = catalog.ok
                        && catalog.value.groups.some(group => group.id === 'deepseek-account' && group.models.length > 0);
            }
        }
        const refs = [...new Set(rows.filter(row => row.entry.provider !== 'deepseek-account').flatMap(row => row.apiKeyEnv === undefined ? [deriveKeyRef(row.entry.provider), ...row.entry.nativeAuth?.env ?? []] : [row.apiKeyEnv]))];
        const credentials = {};
        let credentialError = null;
        for (let index = 0; index < refs.length; index += 64) {
            const response = await this.ctx.remote.credentials.describe(refs.slice(index, index + 64));
            if (response.ok)
                Object.assign(credentials, response.value);
            else {
                credentialError = response.error.message;
                break;
            }
        }
        if (generation !== this.generation)
            return;
        this.store.update((s) => {
            s.status = 'ready';
            s.error = null;
            s.credentialError = credentialError;
            s.writable = writable;
            s.rows = rows.filter(row => row.entry.provider !== 'deepseek-account' || row.accountAvailable === true).map((row) => {
                if (row.entry.provider === 'deepseek-account')
                    return row;
                const named = row.apiKeyEnv === undefined ? undefined : credentials[row.apiKeyEnv];
                const derived = row.apiKeyEnv !== undefined ? undefined : credentials[deriveKeyRef(row.entry.provider)];
                return {
                    ...row,
                    ...named === undefined ? {} : { credential: named },
                    ...derived === undefined ? {} : { derivedCredential: derived },
                    ...credentialError === null ? { credentialChecks: Object.fromEntries((row.apiKeyEnv === undefined ? row.entry.nativeAuth?.env ?? [] : [row.apiKeyEnv])
                            .flatMap((ref) => {
                            const info = credentials[ref];
                            return info === undefined ? [] : [[ref, info]];
                        })) } : {},
                };
            });
            s.namespaces = namespaces;
        });
    }
    settleLoads(generation, settle) {
        if (generation !== this.generation)
            return;
        const pending = [...this.pendingLoads];
        this.pendingLoads.clear();
        for (const load of pending)
            settle(load);
    }
    failLoad(message) {
        this.store.update((s) => {
            s.status = 'error';
            s.error = message;
        });
    }
}
export function providerUsable(row) {
    if (!row.entry.active)
        return false;
    if (row.entry.provider === 'deepseek-account')
        return row.accountAvailable === true;
    if (row.apiKeyEnv === undefined)
        return true;
    return row.credential?.configured === true;
}
export function onboardingReadiness(state) {
    if ((state.status === 'idle' || state.status === 'loading') && state.rows.length === 0) {
        return { kind: 'loading' };
    }
    if (state.status === 'error') {
        return {
            kind: 'unavailable',
            reason: 'load-failed',
        };
    }
    if (state.rows.some(providerUsable))
        return { kind: 'provider-ready' };
    const row = state.rows.find(candidate => candidate.entry.provider === 'deepseek-official'
        && candidate.entry.settingsNs === 'llm-deepseek'
        && candidate.entry.settingsPath.length === 0);
    if (row === undefined)
        return { kind: 'adapter-absent' };
    if (!row.entry.active) {
        return {
            kind: 'unavailable',
            reason: 'provider-inactive',
        };
    }
    if (state.credentialError !== null || row.credential === undefined) {
        return {
            kind: 'unavailable',
            reason: 'credentials-unavailable',
        };
    }
    if (!state.writable) {
        return {
            kind: 'unavailable',
            reason: 'settings-read-only',
        };
    }
    if (!row.credential.writable) {
        return {
            kind: 'unavailable',
            reason: 'credential-read-only',
        };
    }
    return { kind: 'credential-missing' };
}
