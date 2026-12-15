import { assertNever } from "../../../../../util/values/src/index.js";
export function chatRenderKey(entry) {
    switch (entry.kind) {
        case 'node': return JSON.stringify(['node', entry.key, entry.groupPart ?? null]);
        case 'group': return JSON.stringify(['group', entry.key]);
        default: return assertNever(entry);
    }
}
