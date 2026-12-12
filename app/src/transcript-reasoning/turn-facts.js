// The completed-Turn facts TurnTailNodeView reads through `useChat` (packages/client/ui-chat/src/client/chat/
// TurnTailNodeView.tsx:16-40), over the Chat snapshot subset of chat-history.js: whether a later chat node in the Turn
// locks branching, and whether the last Turn ends with reply content (its tail actions stay revealed).
import {hasAssistantReplyContent} from '../client-modules/packages/client/ui-chat/src/client/contract/assistant-content.js';

/** An empty Chat snapshot subset. */
export const EMPTY_CHAT = Object.freeze({nodes:new Map(), locations:{getTurn:() => []}, timeline:{turnOrder:[]}});

/** The last content node of a Turn, past its tail and process rows (and, when asked, its max-tokens warning). */
export function lastContent(snapshot, turn, skipWarning) {
  const keys = snapshot.locations.getTurn(turn);
  for (let index = keys.length - 1; index >= 0; index--) {
    const node = snapshot.nodes.get(keys[index]);
    if (node === undefined || node.kind === 'turn-tail' || node.kind === 'turn-process'
      || (skipWarning && node.kind === 'turn-max-tokens')) continue;
    return node;
  }
  return undefined;
}

/** A later chat node of the Turn than its closing reply (TurnTailNodeView.tsx:31-32). */
export function hasLaterChatNode(snapshot, data) {
  return (lastContent(snapshot, data.turn, true)?.anchorSeq ?? -1) > (data.closing?.finalNode.seq ?? data.seq);
}

/** The last Turn ends with reply content in its last assistant step (TurnTailNodeView.tsx:33-39). */
export function endsWithResponse(snapshot, data) {
  if (snapshot.timeline.turnOrder.at(-1) !== data.turn) return false;
  const last = lastContent(snapshot, data.turn, false);
  const block = last?.kind === 'assistant-step' ? last.data.blocks.findLast(candidate =>
    (candidate.kind !== 'text' && candidate.kind !== 'reasoning') || candidate.text.trim() !== '') : undefined;
  return block !== undefined && hasAssistantReplyContent([block]);
}
