function visibleEntries(entries, selectedPath, showHidden, filterPrefix) {
    const needle = filterPrefix === null ? '' : filterPrefix.toLowerCase();
    const displayable = (entry) => showHidden || !entry.hidden || needle.startsWith('.');
    const matches = (entry) => displayable(entry) && entry.name.toLowerCase().startsWith(needle);
    const narrowing = needle !== '' && entries.some(matches);
    return entries.filter((entry) => {
        if (entry.path === selectedPath)
            return true;
        if (narrowing)
            return matches(entry);
        return showHidden || !entry.hidden;
    });
}
export { visibleEntries };
