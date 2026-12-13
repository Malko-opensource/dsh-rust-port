export function inspectorId(value, label) {
    if (value.length === 0 || value.length > 256) {
        throw new Error(`inspector protocol: ${label} must contain 1 to 256 characters`);
    }
    return value;
}
