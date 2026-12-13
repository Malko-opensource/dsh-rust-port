export const NO_LENS = 'lens:none';

export function lensRowId(id) {
    return `lens:${id}`;
}

export function lensOfRow(row) {
    if (row === NO_LENS)
        return null;
    return row.startsWith('lens:') ? row.slice('lens:'.length) : undefined;
}
