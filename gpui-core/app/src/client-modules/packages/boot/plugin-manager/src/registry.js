export const OFFICIAL_NPM_REGISTRY = 'https://registry.npmjs.org/';
export const NPMMIRROR_REGISTRY = 'https://registry.npmmirror.com/';
export const REGISTRY_URL = /^https?:\/\/\S+$/;
export function normalizeRegistry(url) {
    let parsed;
    try {
        parsed = new URL(url);
    }
    catch (_invalidUrl) { }
    if (parsed === undefined || (parsed.protocol !== 'http:' && parsed.protocol !== 'https:')) {
        throw new Error(`a registry must be an http(s) URL: ${url}`);
    }
    if (!parsed.pathname.endsWith('/'))
        parsed.pathname += '/';
    return parsed.href;
}
export function registryPlan(requested, configured) {
    const own = configured.resolved === null ? null : normalizeRegistry(configured.resolved);
    const fallbacks = configured.fallbackRegistries.map(normalizeRegistry);
    const ownIsPublic = own !== null && (own === OFFICIAL_NPM_REGISTRY || fallbacks.includes(own));
    const keyOf = (registry) => registry === null ? own : normalizeRegistry(registry);
    const known = [];
    const keys = [];
    for (const registry of [configured.registry, ...configured.fallbackRegistries]) {
        if (registry === null && !ownIsPublic)
            continue;
        const key = keyOf(registry);
        if (keys.includes(key))
            continue;
        known.push(registry === null ? null : normalizeRegistry(registry));
        keys.push(key);
    }
    const first = requested === undefined ? configured.registry : requested;
    const firstKey = keyOf(first);
    const normalizedFirst = first === null ? null : normalizeRegistry(first);
    if ((first === null || firstKey === own) && !ownIsPublic)
        return [normalizedFirst];
    if (!keys.includes(firstKey))
        return [normalizedFirst];
    return [normalizedFirst, ...known.filter((_registry, index) => keys[index] !== firstKey)];
}
const NEXT_REGISTRY_KINDS = new Set(['network', 'timeout', 'not-found', 'no-matching-version']);
const ERROR_LINE = /ERR_|ERROR|\berror\b|fatal:|Could not resolve|unable to access|ssh:|\bE[A-Z]{4,}\b/;
export function attributeFailure(kind, log, spec) {
    if (!NEXT_REGISTRY_KINDS.has(kind))
        return 'other';
    const host = spec.kind === 'git' || spec.kind === 'tarball' ? spec.host?.toLowerCase() : undefined;
    if (host === undefined)
        return 'registry';
    const named = log.split('\n').some(line => ERROR_LINE.test(line) && line.toLowerCase().includes(host));
    return named ? 'spec-host' : 'registry';
}
