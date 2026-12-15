export const EMPTY_CONVERSATION_SNAPSHOT = {
    views: { get: () => undefined, grouped: () => undefined },
    activeTargets: new Set(),
};
export function conversationPhase(session, conversation) {
    const active = conversation.activeTargets.size > 0
        || (!session.blank && !session.awaitingFirstTurn)
        || session.running;
    return active ? 'active' : session.promptAttempted ? 'engaging' : 'blank';
}
