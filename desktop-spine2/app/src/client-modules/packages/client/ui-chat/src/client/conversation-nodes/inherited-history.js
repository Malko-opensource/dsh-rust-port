import { chatNode } from "./common.js";
export const inheritedHistoryDefinition = {
    kind: 'inherited-history',
    target: 'chat',
    match: event => event.type === 'session/end-seed' && event.data.inherited === true
        ? { id: 'inherited-history', role: 'start' }
        : null,
    start: () => null,
    update: () => null,
    buildViewNode: (context) => {
        const latest = context.matches.at(-1);
        if (latest === undefined)
            return null;
        return chatNode(context, 'inherited-history', latest.event.seq, {}, {
            location: latest.location, groupTree: 'turn',
        });
    },
};
export function registerInheritedHistoryConversationNode(ctx) {
    ctx.uiConversation.events.register(inheritedHistoryDefinition);
}
