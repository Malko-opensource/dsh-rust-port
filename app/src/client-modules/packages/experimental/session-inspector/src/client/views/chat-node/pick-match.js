import { displayed, inChat } from "./dom.js";
export function matchChatElement(element, root) {
    if (!inChat(element, root) || !displayed(root) || element.closest('[hidden]') !== null)
        return undefined;
    const closest = (selector) => {
        const found = element.closest(selector);
        return found !== null && inChat(found, root) && displayed(found) ? found : undefined;
    };
    const node = closest('[data-chat-node-key]');
    const call = closest('[data-chat-call-id]');
    const group = closest('[data-chat-group-key]');
    const turnElement = closest('[data-chat-turn]');
    const box = call ?? node ?? group ?? turnElement;
    if (box === undefined)
        return undefined;
    const turnValue = turnElement?.dataset.chatTurn;
    const turn = turnValue === undefined || turnValue === '' ? undefined : Number(turnValue);
    return { element: box, target: {
            ...node?.dataset.chatNodeKey === undefined ? {} : { nodeKey: node.dataset.chatNodeKey },
            ...node?.dataset.chatGroupPart === undefined ? {} : { groupPart: node.dataset.chatGroupPart },
            ...node?.dataset.chatFlowKind === undefined ? {} : { nodeKind: node.dataset.chatFlowKind },
            ...call?.dataset.chatCallId === undefined ? {} : { callId: call.dataset.chatCallId },
            ...group?.dataset.chatGroupKey === undefined ? {} : { groupKey: group.dataset.chatGroupKey },
            ...turn !== undefined && Number.isSafeInteger(turn) && turn >= 0 ? { turn } : {},
        } };
}
export function matchChatNodeRow(target, rows) {
    const entries = [...rows];
    if (target.nodeKey !== undefined) {
        const nodes = entries.filter(([, row]) => row.nodeKey === target.nodeKey);
        const exact = nodes.find(([, row]) => row.groupPart === target.groupPart) ?? nodes[0];
        if (exact !== undefined)
            return exact[0];
    }
    if (target.groupKey !== undefined) {
        const group = entries.find(([, row]) => row.groupKey === target.groupKey && row.nodeKey === undefined);
        if (group !== undefined)
            return group[0];
    }
    if (target.turn === undefined)
        return undefined;
    const turn = entries.filter(([, row]) => row.turn === target.turn);
    return (target.step === undefined ? turn[0] : turn.find(([, row]) => row.step === target.step) ?? turn[0])?.[0];
}
