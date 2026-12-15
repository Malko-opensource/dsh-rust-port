export function isRecord(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export function pathOps(base, before, after) {
    const previous = isRecord(before) ? before : {};
    const ops = [];
    for (const [key, value] of Object.entries(after)) {
        const prior = previous[key];
        if (JSON.stringify(prior) === JSON.stringify(value))
            continue;
        if (isRecord(value) && (prior === undefined || isRecord(prior)))
            ops.push(...pathOps([...base, key], prior, value));
        else
            ops.push({ op: 'set', path: [...base, key], value: value });
    }
    for (const key of Object.keys(previous)) {
        if (!(key in after))
            ops.push({ op: 'unset', path: [...base, key] });
    }
    return ops;
}
