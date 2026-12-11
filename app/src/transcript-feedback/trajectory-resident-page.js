const HISTORY_PAGE_NODES = 50;
function containsCall(calls, callId) {
    for (const call of calls) {
        if (call.callId === callId || containsCall(call.subCalls, callId))
            return true;
    }
    return false;
}
function lastCellIndex(turns) {
    let last = 0;
    for (const turn of turns) {
        for (const group of turn.groups) {
            for (const cell of group.cells)
                last = Math.max(last, cell.index);
        }
    }
    return last;
}
function timelineBlock(block) {
    switch (block.kind) {
        case 'text': return { kind: 'text', text: '' };
        case 'reasoning': return { kind: 'reasoning', text: '' };
        case 'image': return block;
        case 'tool-call': return {
            kind: 'tool-call',
            callId: block.callId,
            name: block.name,
            argsRaw: '',
        };
        case 'other': return { kind: 'other', block: null };
    }
}
function partialStructureSignature(partial) {
    if (partial === null)
        return '';
    return partial.blocks.map(block => block.kind === 'tool-call'
        ? `${block.kind}:${block.callId}:${block.name}`
        : block.kind).join('\u0000');
}
export { HISTORY_PAGE_NODES, containsCall, lastCellIndex, timelineBlock, partialStructureSignature };
