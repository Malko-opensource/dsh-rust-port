import { brandNumber, brandString } from "../../../../../connection/brand.js";
export function SessionId(id) {
    return brandString(id);
}
export function SessionSeq(value) {
    if (!Number.isSafeInteger(value) || value < 0 || Object.is(value, -0)) {
        throw new TypeError(`SessionSeq must be a non-negative safe integer, got ${String(value)}`);
    }
    return brandNumber(value);
}
export function SessionLogOffset(value) {
    if (!Number.isSafeInteger(value) || value < 0 || Object.is(value, -0)) {
        throw new TypeError(`SessionLogOffset must be a non-negative safe integer, got ${String(value)}`);
    }
    return brandNumber(value);
}
export const SESSION_FORMAT_VERSION = 4;
