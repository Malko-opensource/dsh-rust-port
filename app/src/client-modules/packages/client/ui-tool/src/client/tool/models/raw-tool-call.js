const parsedCalls = new WeakMap();
export function parsedToolCall(block) {
    if (!('kind' in block) && block.phase === 'preparing')
        return null;
    const cached = parsedCalls.get(block);
    if (cached !== undefined || parsedCalls.has(block))
        return cached ?? null;
    const call = 'kind' in block ? block.call : block;
    if (call === null) {
        parsedCalls.set(block, null);
        return null;
    }
    let value;
    try {
        value = JSON.parse(call.argsRaw);
    }
    catch {
        parsedCalls.set(block, null);
        return null;
    }
    if (typeof value !== 'object' || value === null || Array.isArray(value)) {
        parsedCalls.set(block, null);
        return null;
    }
    const parsed = { name: call.name, args: value };
    parsedCalls.set(block, parsed);
    return parsed;
}
export function singleResultText(block) {
    if (block.content.length !== 1)
        return undefined;
    const only = block.content[0];
    return only?.type === 'text' ? only.text : undefined;
}
