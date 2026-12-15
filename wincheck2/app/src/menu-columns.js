export function menuIconColumns(entries, contextual) {
    const aligned = new Set();
    if (!contextual)
        return aligned;
    let group = [];
    const finish = () => {
        if (group.some(entry => !('type' in entry) && entry.icon !== undefined)) {
            for (const entry of group)
                aligned.add(entry);
        }
        group = [];
    };
    for (const entry of entries) {
        if ('type' in entry && entry.type === 'separator')
            finish();
        else
            group.push(entry);
    }
    finish();
    return aligned;
}
