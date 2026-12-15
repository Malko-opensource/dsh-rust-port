// Port of the stage helpers of packages/client/ui-tool/src/client/tool/ToolCallTree.tsx:11-19.

/**
 * The stage-specific owner data of one Tool call block.
 * @param block - a preparing or started call, or a settled result node.
 * @returns `{phase, block}`.
 */
export function toolCallPhase(block) {
  if ('kind' in block) return {phase:'result', block};
  return block.phase === 'preparing' ? {phase:'preparing', block} : {phase:'start', block};
}

/** Resolve a Tool call's wire name from its current stage. */
export function callName(call) {
  return call.phase === 'result' ? call.block.call?.name ?? '' : call.block.name;
}

/** Sub-call count above which a call lists only its first sub-calls, followed by an omission row. */
export const SUB_CALL_LIST_LIMIT = 24;
/** Sub-calls listed in a list above the limit until the omission row is first activated; each activation doubles the count. */
export const SUB_CALL_LIST_INITIAL = 20;
