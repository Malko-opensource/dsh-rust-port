import { chatNode } from "./common.js";
import { displayFailure } from "./event-projection.js";
function lastStep(context) {
    const location = context.start?.location ?? context.matches[0]?.location;
    if (location?.kind !== 'turn' && location?.kind !== 'step')
        return 0;
    return location.turn.steps.at(-1)?.step ?? 0;
}
function endFailure(reason) {
    switch (reason.kind) {
        case 'error':
            return reason.error;
        case 'aborted':
            return reason.reason.kind === 'hook' && reason.reason.reason === 'deepseek-account/signed-out'
                ? { message: 'Stopped because you signed out of DeepSeek.', code: 'ACCOUNT_SIGNED_OUT' }
                : undefined;
        case 'interrupted':
            return { message: 'The DSH process exited before this turn finished.', code: 'INTERRUPTED' };
        default:
            return undefined;
    }
}
function failureFrom(match) {
    if (match.event.type !== 'turn/end')
        return undefined;
    const failure = endFailure(match.event.data.reason);
    if (failure === undefined)
        return undefined;
    const display = displayFailure(failure);
    return {
        seq: match.event.seq,
        time: match.event.time,
        message: display.message,
        ...(display.code === undefined ? {} : { code: display.code }),
    };
}
function fallbackState(context) {
    const end = context.matches.find(match => failureFrom(match) !== undefined);
    if (end?.event.type !== 'turn/end')
        return undefined;
    const failure = failureFrom(end);
    if (failure === undefined)
        return undefined;
    return { turn: end.event.data.turn, failure };
}
export const turnErrorDefinition = {
    kind: 'turn-error',
    target: 'chat',
    match: (event) => {
        if (event.type === 'turn/start')
            return { id: String(event.data.turn), role: 'start' };
        if (event.type === 'turn/end' && endFailure(event.data.reason) !== undefined) {
            return { id: String(event.data.turn), role: 'update' };
        }
        return null;
    },
    start: (_context, match) => {
        if (match.event.type !== 'turn/start')
            throw new Error('turn-error start requires turn/start');
        return { turn: match.event.data.turn };
    },
    update: (context, match) => {
        const failure = failureFrom(match);
        return failure === undefined ? context.state : { ...context.state, failure };
    },
    buildViewNode: (context) => {
        const state = context.state ?? fallbackState(context);
        if (state?.failure === undefined)
            return null;
        const failure = state.failure;
        const node = {
            kind: 'turn-error',
            seq: failure.seq,
            time: failure.time,
            turn: state.turn,
            step: lastStep(context),
            message: failure.message,
            ...failure.code === undefined ? {} : { code: failure.code },
        };
        return chatNode(context, 'turn-error', node.seq, node, { groupTree: 'turn' });
    },
};
export function registerTurnErrorConversationNode(ctx) {
    ctx.uiConversation.events.register(turnErrorDefinition);
}
