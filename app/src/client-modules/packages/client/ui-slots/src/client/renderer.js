export function standardHookPropName(name) {
    return `use${name[0]?.toUpperCase() ?? ''}${name.slice(1)}`;
}
export class StaleAuthorizationError extends Error {
}
export class SlotOwnershipError extends Error {
}
