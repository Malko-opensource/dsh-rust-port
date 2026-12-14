export function formatProgress(value, decimals = 2) {
    const percent = Math.max(0, Math.min(1, value)) * 100;
    return Math.min(percent, value < 1 ? 100 - 10 ** -decimals : 100).toFixed(decimals);
}

export function formatWeight(weight) {
    return String(Number(weight.toFixed(2)));
}
