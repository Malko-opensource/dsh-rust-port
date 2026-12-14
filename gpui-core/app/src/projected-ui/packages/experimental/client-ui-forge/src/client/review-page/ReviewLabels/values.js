export function fittingLabels(widths, available, chip) {
    let used = 0;
    for (const width of widths)
        used += width;
    if (used <= available)
        return widths.length;
    let shown = 0;
    used = 0;
    for (const width of widths) {
        if (used + width + chip > available)
            break;
        used += width;
        shown += 1;
    }
    return shown;
}
