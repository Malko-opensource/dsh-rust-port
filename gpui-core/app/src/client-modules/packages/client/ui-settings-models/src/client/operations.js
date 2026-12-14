export function createModelsOperations(ctx) {
    return {
        storeCredential: async (ref, value) => {
            const response = await ctx.remote.credentials.set(ref, value);
            return response.ok ? undefined : response.error.message;
        },
        removeCredential: async (ref) => {
            const response = await ctx.remote.credentials.unset(ref);
            return response.ok ? undefined : response.error.message;
        },
        writeSettings: async (ns, ops, expectedRevision) => {
            const response = await ctx.remote.settings.mutate(ns, ops, expectedRevision);
            if (response.ok)
                return { kind: 'written', view: response.value };
            const { code, message } = response.error;
            return code === 'settings/conflict' ? { kind: 'conflict', message } : { kind: 'refused', message };
        },
        discoverModels: async (settingsNs, request) => {
            const response = await ctx.remote.llm.discoverModels(settingsNs, request);
            return response.ok
                ? { kind: 'found', models: response.value }
                : { kind: 'refused', message: response.error.message };
        },
    };
}
