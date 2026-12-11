export function menuTargetKey(target) {
    return JSON.stringify(target, (_key, value) => {
        if (typeof value !== 'object' || value === null || Array.isArray(value))
            return value;
        return Object.fromEntries(Object.entries(value).sort(([left], [right]) => left.localeCompare(right)));
    });
}
