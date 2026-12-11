export function groupOptions(options) {
    const groups = new Map();
    for (const option of options) {
        const name = option.group?.name;
        const existing = groups.get(name);
        if (existing !== undefined)
            existing.rows.push(option);
        else
            groups.set(name, { group: option.group, rows: [option] });
    }
    return [...groups.values()];
}
