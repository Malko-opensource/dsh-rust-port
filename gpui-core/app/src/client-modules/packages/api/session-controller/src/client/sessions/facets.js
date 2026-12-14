export function heldFacets(facets) {
    if (facets === undefined)
        return [];
    return Object.keys(facets).filter(facet => facets[facet] === true);
}
function freezeRetainedBy(counts) {
    Object.setPrototypeOf(counts, null);
    return Object.freeze(counts);
}
export const EMPTY_RETAIN_INFO = Object.freeze({ referenceCount: 0, retainedBy: freezeRetainedBy({}) });
export function shiftRetention(info, use, delta) {
    const referenceCount = info.referenceCount + delta;
    if (referenceCount === 0)
        return EMPTY_RETAIN_INFO;
    const { [use.source]: sourceCount = 0, ...otherSources } = info.retainedBy;
    const nextSource = sourceCount + delta;
    const retainedBy = freezeRetainedBy(nextSource > 0 ? { ...otherSources, [use.source]: nextSource } : otherSources);
    const retainedFacets = shiftFacetCounts(info.retainedFacets, use.facets, delta);
    const connectionCount = (info.connectionCount ?? 0) + (use.connected ? delta : 0);
    return Object.freeze({
        referenceCount,
        retainedBy,
        ...(retainedFacets === undefined ? {} : { retainedFacets }),
        ...(connectionCount === 0 ? {} : { connectionCount }),
    });
}
function shiftFacetCounts(counts, facets, delta) {
    if (facets.length === 0)
        return counts;
    const next = new Map(Object.entries(counts ?? {}));
    for (const facet of facets)
        next.set(facet, (next.get(facet) ?? 0) + delta);
    const positive = [...next].filter(([, count]) => count > 0);
    if (positive.length === 0)
        return undefined;
    const record = Object.assign(Object.create(null), Object.fromEntries(positive));
    return Object.freeze(record);
}
