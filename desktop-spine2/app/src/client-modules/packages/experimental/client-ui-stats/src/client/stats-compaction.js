import { cacheHitRate, cacheReadTokens, cacheWriteTokens, contextTokens, isNumber, outputTokens, } from "./stats-usage.js";
export function compactionEventId(event) {
    if (event.type !== 'compaction/start'
        && event.type !== 'compaction/summary'
        && event.type !== 'compaction/end')
        return null;
    const value = event.data.compactionId;
    return typeof value === 'string' && value !== '' ? value : null;
}
function textChars(blocks) {
    let chars = 0;
    for (const block of blocks) {
        if (block.type === 'text' && typeof block.text === 'string')
            chars += block.text.length;
    }
    return chars;
}
export function newCompactionState(event) {
    if (event.type !== 'compaction/start') {
        throw new Error('stats-compaction start requires compaction/start');
    }
    return {
        compactionId: event.data.compactionId,
        turn: event.data.turn,
        startSeq: event.seq,
        startTime: event.time,
        summarySeq: null,
        endSeq: null,
        endTime: null,
        error: null,
        provider: null,
        model: null,
        usage: null,
        shadowedTokens: null,
        summaryChars: null,
        checkpointSeq: null,
    };
}
export function foldCompaction(state, event) {
    if (event.type === 'compaction/summary') {
        return {
            ...state,
            summarySeq: event.seq,
            provider: event.data.provider,
            model: event.data.model,
            usage: event.data.usage ?? null,
            shadowedTokens: event.data.shadowedTokenCount,
            summaryChars: textChars(event.data.summary),
        };
    }
    if (event.type === 'compaction/end') {
        return {
            ...state,
            turn: state.turn ?? event.data.turn,
            endSeq: event.seq,
            endTime: event.time,
            error: event.data.error ?? null,
        };
    }
    return state;
}
export function compactionMetrics(state) {
    const usage = state.usage;
    const endTime = state.endTime;
    return {
        compactionId: state.compactionId,
        turn: state.turn,
        startTime: state.startTime,
        endTime,
        wall: isNumber(endTime) ? Math.max(0, endTime - state.startTime) : null,
        running: state.endSeq === null,
        context: contextTokens(usage),
        output: outputTokens(usage),
        cacheHit: cacheHitRate(usage),
        cacheRead: cacheReadTokens(usage),
        cacheWrite: cacheWriteTokens(usage),
        provider: state.provider,
        model: state.model,
        shadowedTokens: state.shadowedTokens,
        summaryChars: state.summaryChars,
        error: state.error,
    };
}
