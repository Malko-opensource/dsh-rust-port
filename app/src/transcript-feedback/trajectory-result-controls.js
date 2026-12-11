import {codeProgram} from "../client-modules/packages/client/ui-trajectory/src/client/code-program.js";
export function stateOf(record) {
    if (record.cell.isError)
        return 'error';
    if (record.cell.kind === 'compacted' && record.cell.timeSeconds === null)
        return 'running';
    if (record.cell.assistantMetrics?.completedTime === null)
        return 'running';
    if ((record.cell.kind === 'tool' || record.cell.kind === 'subtool')
        && record.cell.outputDetail === undefined)
        return 'running';
    return 'complete';
}
export function hasResultTab(record) {
  return (record.cell.kind === "tool" || record.cell.kind === "subtool") && Boolean(record.cell.outputDetail || codeProgram(record.cell) !== undefined);
}
export function selectedResultSeq(activeTab, selected) { return activeTab === 'output' ? selected?.cell.resultSeq : undefined; }
export function selectedResultValue(liveResult, resultSeq, watchToolResult) { return liveResult?.seq === resultSeq && liveResult?.owner === watchToolResult ? liveResult?.value : undefined; }
export function observeSelectedResult(resultSeq, watchToolResult, setLiveResult) {
        setLiveResult(undefined);
        if (resultSeq === undefined || watchToolResult === undefined)
            return;
        let active = true;
        const dispose = watchToolResult(resultSeq, (value) => {
            if (active)
                setLiveResult({ seq: resultSeq, owner: watchToolResult, value });
        });
        return () => { active = false; dispose(); };
    }
