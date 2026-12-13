import { inspectorId } from "./identity.js";
import { isPlainObject } from "./json.js";
export function exactObject(value, keys, label) {
    if (!isPlainObject(value))
        throw new Error(`inspector protocol: ${label} must be an object`);
    exactKeys(value, keys, label);
    return value;
}
export function exactKeys(value, keys, label) {
    const allowed = new Set(keys);
    for (const key of Reflect.ownKeys(value)) {
        if (typeof key !== 'string' || !allowed.has(key)) {
            throw new Error(`inspector protocol: ${label} has unknown field ${JSON.stringify(String(key))}`);
        }
    }
}
export function wireId(value, label) {
    if (typeof value !== 'string')
        throw new Error(`inspector protocol: ${label} must be a string`);
    return inspectorId(value, label);
}
export function optionalString(value, key) {
    const item = value[key];
    if (item === undefined)
        return {};
    if (typeof item !== 'string')
        throw new Error(`inspector protocol: ${key} must be a string`);
    return { [key]: item };
}
export function optionalBoolean(value, key) {
    const item = value[key];
    if (item === undefined)
        return {};
    if (typeof item !== 'boolean')
        throw new Error(`inspector protocol: ${key} must be a boolean`);
    return { [key]: item };
}
export function optionalNonNegativeNumber(value, key) {
    const item = value[key];
    if (item === undefined)
        return {};
    if (typeof item !== 'number' || !Number.isFinite(item) || item < 0) {
        throw new Error(`inspector protocol: ${key} must be a non-negative finite number`);
    }
    return { [key]: item };
}
