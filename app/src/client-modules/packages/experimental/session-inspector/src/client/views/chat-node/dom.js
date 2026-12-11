export function displayed(element) {
    if (!element.isConnected || element.closest('[hidden]') !== null)
        return false;
    for (let parent = element; parent !== null; parent = parent.parentElement) {
        const style = getComputedStyle(parent);
        if (style.display === 'none' || style.visibility === 'hidden')
            return false;
    }
    return true;
}
export function mainChatRoot() {
    return [...document.querySelectorAll('[data-slot="main.conversation"] [data-slot="conversation.view"] [data-chat-flow]')]
        .find(element => element.closest('[data-sidebar-right-session], [data-step-process-body]') === null && displayed(element));
}
export function inChat(element, root) {
    return root.contains(element) && element.closest('[data-sidebar-right-session]') === null
        && element.closest('[data-slot="conversation.view"]') === root.closest('[data-slot="conversation.view"]');
}
export function findChatTargets(root, targets) {
    const fields = ['chatCallId', 'chatNodeKey', 'chatGroupKey', 'chatTurn'];
    const indexed = {
        chatCallId: new Map(), chatNodeKey: new Map(),
        chatGroupKey: new Map(), chatTurn: new Map(),
    };
    for (const element of root.querySelectorAll('[data-chat-call-id], [data-chat-node-key], [data-chat-group-key], [data-chat-turn]')) {
        if (!inChat(element, root))
            continue;
        for (const field of fields) {
            const value = element.dataset[field];
            if (value === undefined)
                continue;
            const matches = indexed[field].get(value);
            if (matches === undefined)
                indexed[field].set(value, [element]);
            else
                matches.push(element);
        }
    }
    const found = new Set();
    const add = (field, value, part) => {
        if (value === undefined)
            return;
        for (const element of indexed[field].get(value) ?? []) {
            if (part === undefined || element.dataset.chatGroupPart === part)
                found.add(element);
        }
    };
    const turns = new Set();
    const preferredTurn = targets.find(target => target.turn !== undefined)?.turn;
    let preferredTurnAdded = false;
    for (const [index, target] of targets.entries()) {
        if (index > 0 && preferredTurn !== undefined && target.turn !== preferredTurn && !preferredTurnAdded) {
            add('chatTurn', String(preferredTurn));
            preferredTurnAdded = true;
        }
        add('chatCallId', target.callId);
        add('chatNodeKey', target.nodeKey, target.groupPart);
        add('chatNodeKey', target.nodeKey);
        add('chatCallId', target.rootCallId);
        add('chatGroupKey', target.groupKey);
        if (target.turn !== undefined)
            turns.add(target.turn);
    }
    for (const turn of turns) {
        if (!preferredTurnAdded || turn !== preferredTurn)
            add('chatTurn', String(turn));
    }
    return [...found];
}
