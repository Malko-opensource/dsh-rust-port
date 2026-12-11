export function tailPageStart(entries, rule) {
    if (rule === undefined)
        return 0;
    let messages = 0;
    let turns = 0;
    for (let index = entries.length - 1; index > 0; index--) {
        const type = entries[index]?.event.type;
        if (type === 'user/message' || type === 'assistant/message')
            messages++;
        if (type !== 'turn/start')
            continue;
        turns++;
        if (messages >= rule.minMessages && turns >= rule.minTurns)
            return index;
    }
    return 0;
}
export function isDurableEntry(entry) {
    return entry.type === 'event';
}
