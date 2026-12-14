export function selectApplicationApproval(pending) {
    if (pending?.kind !== 'question' || pending.questions.length !== 1)
        return null;
    const item = pending.questions[0];
    if ((item.id !== 'cua-app-access' && item.id !== 'cua-system-input') || item.intent?.kind !== 'approval')
        return null;
    return { pending, item, intent: item.intent };
}
