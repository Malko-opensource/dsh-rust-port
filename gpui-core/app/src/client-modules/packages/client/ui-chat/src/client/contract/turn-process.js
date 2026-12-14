export function sameTurnProcessSpec(left, right) {
    return left.turn === right.turn
        && left.controlAnchorSeq === right.controlAnchorSeq
        && left.processStartSeq === right.processStartSeq
        && left.answerAnchorSeq === right.answerAnchorSeq
        && left.answerStep === right.answerStep
        && left.inlineReasoning === right.inlineReasoning
        && left.messageCount === right.messageCount
        && left.toolCallCount === right.toolCallCount
        && left.subagentCount === right.subagentCount;
}
export function isSubagentDelegationTool(name) {
    return name === 'subagent' || name.startsWith('subagent_');
}
export function turnProcessAlwaysOpen(node) {
    const location = node?.location;
    if (location?.kind !== 'turn' && location?.kind !== 'step')
        return false;
    const reason = location.turn.end?.data.reason.kind;
    return location.turn.status === 'open' || reason === 'aborted' || reason === 'interrupted' || reason === 'error';
}
