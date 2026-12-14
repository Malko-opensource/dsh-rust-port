export function humanize(value) {
    const segment = value.split('/').pop() ?? value;
    const words = segment
        .replace(/^dsh-/, '')
        .replace(/^experimental-/, '')
        .replace(/([a-z0-9])([A-Z])/g, '$1 $2')
        .replace(/[-_]+/g, ' ')
        .trim();
    const sentence = words.toLowerCase();
    return sentence === '' ? value : sentence.charAt(0).toUpperCase() + sentence.slice(1);
}

export function pluginDisplayName(group, language) {
    const titles = group.titles;
    const localized = titles?.[language];
    if (localized !== undefined && localized !== '')
        return localized;
    const english = titles?.en;
    const packageSegment = group.package?.split('/').pop();
    const packageWords = packageSegment?.replace(/^(dsh|experimental)-/, '');
    if (english !== undefined && english !== '' && english !== packageSegment && english !== packageWords) {
        return english;
    }
    return humanize(packageSegment ?? group.plugin);
}

export function pluginExposure(selection, plugin) {
    const policy = selection.find(entry => entry.plugin === plugin);
    if (policy === undefined || policy.mode === 'none')
        return 'none';
    return policy.mode === 'all' ? 'all' : 'partial';
}

export function policyEndpoints(offered, policy) {
    const endpoints = offered.find(group => group.plugin === policy.plugin)?.endpoints ?? [];
    if (policy.mode === 'all')
        return endpoints;
    if (policy.mode === 'none')
        return [];
    return (policy.endpoints ?? []).filter(endpoint => endpoints.includes(endpoint));
}

export function endpointSelected(offered, selection, plugin, endpoint) {
    const policy = selection.find(entry => entry.plugin === plugin);
    return policy === undefined ? false : policyEndpoints(offered, policy).includes(endpoint);
}

export function replacePolicy(selection, policy) {
    return [...selection.filter(entry => entry.plugin !== policy.plugin), policy];
}

export function setPluginExposure(offered, selection, plugin, exposure) {
    if (exposure === 'none')
        return selection.filter(policy => policy.plugin !== plugin);
    if (exposure === 'all')
        return replacePolicy(selection, { plugin, mode: 'all' });
    const existing = selection.find(policy => policy.plugin === plugin);
    const endpoints = existing === undefined ? [] : policyEndpoints(offered, existing);
    return replacePolicy(selection, { plugin, mode: 'selected', endpoints: [...endpoints].sort() });
}

export function setEndpointSelected(offered, selection, plugin, endpoint, selected) {
    const offeredGroup = offered.find(group => group.plugin === plugin);
    if (offeredGroup === undefined || !offeredGroup.endpoints.includes(endpoint))
        return selection;
    const existing = selection.find(policy => policy.plugin === plugin);
    const endpoints = new Set(existing === undefined ? [] : policyEndpoints(offered, existing));
    if (selected)
        endpoints.add(endpoint);
    else
        endpoints.delete(endpoint);
    return replacePolicy(selection, { plugin, mode: 'selected', endpoints: [...endpoints].sort() });
}

export function selectionForOffered(offered, selection) {
    return offered.flatMap((group) => {
        const policy = selection.find(entry => entry.plugin === group.plugin);
        if (policy === undefined || policy.mode === 'none')
            return [];
        if (policy.mode === 'all')
            return [{ plugin: group.plugin, mode: 'all' }];
        const endpoints = (policy.endpoints ?? []).filter(endpoint => group.endpoints.includes(endpoint)).sort();
        return endpoints.length === 0 ? [] : [{ plugin: group.plugin, mode: 'selected', endpoints }];
    });
}

export function selectionKeys(offered, selection) {
    const keys = [];
    for (const policy of selection) {
        for (const endpoint of policyEndpoints(offered, policy)) {
            keys.push(`${policy.plugin}\u0000${endpoint}`);
        }
    }
    return keys.sort();
}

export function sameKeys(left, right) {
    return left.length === right.length && left.every((key, index) => key === right[index]);
}
