import { trajectoryRecordId } from "../client-modules/packages/client/ui-trajectory/src/client/trajectory-record.js";
const COLLAPSED_SUMMARY_LABEL_KEY = {
    turn: 'request.collapsedTurn',
    assistant: 'request.collapsedAssistant',
    tool: 'request.collapsedTool',
};
function flattenRecords(turns) {
    return turns.flatMap((turn, section) => {
        let firstInSection = true;
        const records = turn.groups.flatMap((group) => {
            return group.cells.map((cell, index) => {
                const turnStart = firstInSection
                    && cell.requestOnly !== true
                    && cell.kind !== 'system'
                    && (cell.kind !== 'compacted' || turn.turn === null);
                if (turnStart)
                    firstInSection = false;
                return {
                    turn: turn.turn,
                    section,
                    group: group.title,
                    groupStart: index === 0,
                    turnStart,
                    cell,
                    turnEnd: false,
                };
            });
        });
        const last = records.at(-1);
        if (last !== undefined)
            last.turnEnd = true;
        return records;
    });
}
function filterRecords(records, matches) {
    const filtered = records
        .filter(record => record.cell.requestOnly !== true && matches.has(record.cell.index))
        .map(record => ({ ...record, groupStart: false, turnStart: false, turnEnd: false }));
    const startedSections = new Set();
    for (const [index, record] of filtered.entries()) {
        const previous = filtered[index - 1];
        const next = filtered[index + 1];
        record.groupStart = previous === undefined
            || previous.section !== record.section
            || previous.group !== record.group;
        record.turnStart = !startedSections.has(record.section)
            && record.cell.kind !== 'system'
            && (record.cell.kind !== 'compacted' || record.turn === null);
        if (record.turnStart)
            startedSections.add(record.section);
        record.turnEnd = next === undefined || next.section !== record.section;
    }
    return filtered;
}
function requestKey(turn, group) {
    return `${turn}\u0000${group}`;
}
function summarizeTurn(records, requestGroups, t) {
    const steps = new Set(records
        .map(record => requestKey(record.turn, record.group))
        .filter(key => requestGroups.has(key))).size;
    const toolCalls = records.filter(record => record.cell.kind === 'tool' || record.cell.kind === 'subtool').length;
    return [
        t(steps === 1 ? 'summary.steps.one' : 'summary.steps.other', { count: steps }),
        t(toolCalls === 1 ? 'summary.toolCalls.one' : 'summary.toolCalls.other', {
            count: toolCalls,
        }),
    ].join(' · ');
}
function collapseTurnRecords(records, collapsedTurns, requestGroups, t) {
    const recordsByTurn = new Map();
    for (const record of records) {
        if (record.turn === null)
            continue;
        const turnRecords = recordsByTurn.get(record.turn) ?? [];
        turnRecords.push(record);
        recordsByTurn.set(record.turn, turnRecords);
    }
    return records.flatMap((record) => {
        if (record.turn === null || !collapsedTurns.has(record.turn))
            return [record];
        const turnRecords = recordsByTurn.get(record.turn) ?? [record];
        if (record.cell.requestOnly === true || record.cell.kind === 'system')
            return [record];
        const contentRecords = turnRecords.filter(candidate => candidate.cell.requestOnly !== true && candidate.cell.kind !== 'system');
        if (contentRecords.length <= 1)
            return [record];
        if (record.cell.index !== contentRecords[0]?.cell.index)
            return [];
        return [
            { ...record, turnEnd: false },
            {
                ...record,
                groupStart: false,
                turnStart: false,
                turnEnd: true,
                collapsedSummary: summarizeTurn(contentRecords.slice(1), requestGroups, t),
                collapsedSummaryKind: 'turn',
            },
        ];
    });
}
function assistantToolCalls(records, assistantIndex) {
    const at = records.findIndex(record => record.cell.index === assistantIndex);
    if (at === -1 || records[at]?.cell.kind !== 'message')
        return [];
    const calls = [];
    for (let i = at + 1; i < records.length; i++) {
        const record = records[i];
        if (record === undefined)
            break;
        if (record.cell.kind !== 'tool' && record.cell.kind !== 'subtool')
            break;
        calls.push(record);
    }
    return calls;
}
function summarizeCalls(records, t) {
    const names = [...new Set(records.map((record) => {
            const separator = record.cell.text.indexOf(' · ');
            return separator === -1 ? record.cell.text : record.cell.text.slice(0, separator);
        }).filter(name => name !== ''))];
    const count = records.length;
    const summary = t(count === 1 ? 'summary.toolCalls.one' : 'summary.toolCalls.other', { count });
    return names.length > 0 ? `${summary} · ${names.join(', ')}` : summary;
}
function collapseCallRecords(records, collapsedIds, kind, t) {
    const out = [];
    for (let i = 0; i < records.length; i++) {
        const record = records[i];
        if (record === undefined)
            continue;
        out.push(record);
        if (record.collapsedSummary !== undefined
            || record.cell.kind !== (kind === 'assistant' ? 'message' : 'tool')
            || !collapsedIds.has(trajectoryRecordId(record.cell)))
            continue;
        const calls = [];
        for (let j = i + 1; j < records.length; j++) {
            const candidate = records[j];
            if (candidate === undefined
                || candidate.collapsedSummary !== undefined
                || (candidate.cell.kind !== 'tool' && candidate.cell.kind !== 'subtool')
                || (kind === 'tool' && candidate.cell.kind !== 'subtool'))
                break;
            calls.push(candidate);
        }
        if (calls.length === 0)
            continue;
        const last = calls.at(-1);
        out[out.length - 1] = { ...record, turnEnd: false };
        out.push({
            ...record,
            groupStart: false,
            turnStart: false,
            turnEnd: last?.turnEnd ?? false,
            collapsedSummary: summarizeCalls(calls, t),
            collapsedSummaryKind: kind,
        });
        i += calls.length;
    }
    return out;
}
function parentRecords(records, record) {
    if (record.cell.kind !== 'tool' && record.cell.kind !== 'subtool')
        return {};
    const at = records.findIndex(candidate => candidate.cell.index === record.cell.index);
    if (at === -1)
        return {};
    let tool;
    if (record.cell.kind === 'subtool') {
        for (let i = at - 1; i >= 0; i--) {
            const candidate = records[i];
            if (candidate === undefined
                || candidate.turn !== record.turn
                || candidate.group !== record.group)
                break;
            if (candidate.cell.kind === 'tool') {
                tool = candidate;
                break;
            }
        }
    }
    const parentCallId = tool?.cell.callId ?? record.cell.callId;
    let message;
    if (parentCallId !== undefined) {
        message = records.find(candidate => candidate.turn === record.turn
            && candidate.cell.kind === 'message'
            && candidate.cell.sourceBlocks?.some(block => block.callId === parentCallId) === true);
    }
    return { ...(message === undefined ? {} : { message }), ...(tool === undefined ? {} : { tool }) };
}
export { COLLAPSED_SUMMARY_LABEL_KEY, flattenRecords, filterRecords, requestKey, collapseTurnRecords, assistantToolCalls, collapseCallRecords, parentRecords };
