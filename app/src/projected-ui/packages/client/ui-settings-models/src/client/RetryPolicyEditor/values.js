export function modeOf(branch) {
    const mode = branch.dict?.['mode']?.value;
    return typeof mode === 'string' ? mode : undefined;
}

export function retryPolicyDefaults(schema, node, inherited) {
    const branches = new Map((node.list ?? []).flatMap((branch) => {
        const mode = modeOf(branch);
        return mode === undefined ? [] : [[mode, branch]];
    }));
    const modes = [...branches.keys()];
    const stored = schema.getPath(inherited, ['mode']);
    return {
        modes,
        mode: typeof stored === 'string' && branches.has(stored) ? stored : modes[0] ?? '',
        branch: mode => typeof mode === 'string' ? branches.get(mode) : undefined,
        value: (branch, path) => {
            const value = schema.getPath(inherited, path);
            if (value !== undefined)
                return value;
            const fallback = schema.nodeAtPath(branch, path)?.meta.default;
            return fallback;
        },
    };
}
