export function parseCallbackRectangle(payload) {
    const values = payload.split(',').slice(0, 4).map(Number);
    const [x, y, width, height] = values;
    if (x === undefined || y === undefined || width === undefined || height === undefined
        || values.some(value => !Number.isFinite(value)))
        return undefined;
    return { x, y, width, height };
}
function integer(value) {
    if (typeof value === 'string' && /^-?\d+$/.test(value.trim()))
        value = Number(value);
    return typeof value === 'number' && Number.isSafeInteger(value) ? value : undefined;
}
function fields(payload, count) {
    const values = payload.split(',').map(integer);
    if (values.length !== count || !values.every((value) => value !== undefined))
        return undefined;
    return values;
}
function rectangle(values) {
    const [x, y, width, height] = values;
    if (x === undefined || y === undefined || width === undefined || height === undefined || width < 0 || height < 0)
        return undefined;
    return { x, y, width, height };
}
export function parseCellCursor(payload) {
    const values = fields(payload, 6);
    if (!values || values.slice(4).some(value => value < 0))
        return undefined;
    return rectangle(values);
}
export function parseGraphicSelection(payload) {
    const jsonStart = payload.indexOf('{');
    let prefix = jsonStart < 0 ? payload : payload.slice(0, jsonStart).trimEnd();
    if (jsonStart >= 0) {
        if (!prefix.endsWith(','))
            return undefined;
        prefix = prefix.slice(0, -1);
    }
    const values = fields(prefix, 5);
    return values && rectangle(values);
}
