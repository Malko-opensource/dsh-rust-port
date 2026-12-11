export function readAccess(value) {
    if (typeof value !== 'object' || value === null)
        return undefined;
    const access = value;
    if ((access.mode !== 'open' && access.mode !== 'selected')
        || !Array.isArray(access.selected) || !Array.isArray(access.deploymentAllowedSubjectIds))
        return undefined;
    return {
        mode: access.mode,
        selectedCount: access.selected.length,
        deploymentCount: access.deploymentAllowedSubjectIds.length,
    };
}
function readEndpointList(value) {
    if (!Array.isArray(value))
        return undefined;
    const endpoints = [];
    for (const endpoint of value) {
        if (typeof endpoint !== 'string')
            return undefined;
        endpoints.push(endpoint);
    }
    return endpoints;
}
export function readPluginAccess(value) {
    return value === 'all' || value === 'custom' ? value : 'none';
}
export function readOfferedPlugins(value) {
    if (!Array.isArray(value))
        return [];
    return value.flatMap((entry) => {
        if (typeof entry !== 'object' || entry === null)
            return [];
        const group = entry;
        if (typeof group.plugin !== 'string' || group.plugin === '')
            return [];
        const endpoints = readEndpointList(group.endpoints);
        if (endpoints === undefined)
            return [];
        const packageName = typeof group.package === 'string' && group.package !== '' ? group.package : undefined;
        const titles = readTitles(group.titles);
        const descriptions = readDescriptions(group.descriptions);
        return [{
                plugin: group.plugin,
                ...(packageName === undefined ? {} : { package: packageName }),
                ...(titles === undefined ? {} : { titles }),
                endpoints,
                ...(descriptions === undefined ? {} : { descriptions }),
            }];
    });
}
function readTitles(value) {
    if (typeof value !== 'object' || value === null || Array.isArray(value))
        return undefined;
    const titles = {};
    for (const [language, title] of Object.entries(value)) {
        if (typeof title === 'string' && title !== '')
            titles[language] = title;
    }
    return titles;
}
function readDescriptions(value) {
    if (typeof value !== 'object' || value === null || Array.isArray(value))
        return undefined;
    const descriptions = {};
    for (const [endpoint, description] of Object.entries(value)) {
        if (typeof description === 'string' && description !== '')
            descriptions[endpoint] = description;
    }
    return Object.keys(descriptions).length === 0 ? undefined : descriptions;
}
export function readViewerPolicies(value) {
    if (!Array.isArray(value))
        return [];
    return value.flatMap((entry) => {
        if (typeof entry !== 'object' || entry === null)
            return [];
        const policy = entry;
        if (typeof policy.plugin !== 'string' || policy.plugin === '')
            return [];
        if (policy.mode !== 'all' && policy.mode !== 'none' && policy.mode !== 'selected')
            return [];
        const endpoints = policy.endpoints === undefined ? undefined : readEndpointList(policy.endpoints);
        if (policy.endpoints !== undefined && endpoints === undefined)
            return [];
        return [{ plugin: policy.plugin, mode: policy.mode, ...(endpoints === undefined ? {} : { endpoints }) }];
    });
}
