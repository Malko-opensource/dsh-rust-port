export const SHORT = 7;

export function commitsLabel(chosen, t) {
    if (chosen === null)
        return t('commits.all');
    if (chosen.from === chosen.to)
        return chosen.from.slice(0, SHORT);
    return t('commits.range', { from: chosen.from.slice(0, SHORT), to: chosen.to.slice(0, SHORT) });
}
