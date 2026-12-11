import { chatNode } from "./common.js";
function requestPromptAnchor(match, previous, isInitial) {
    if (match.location.kind !== 'step')
        return match.event.seq;
    if (previous === undefined && !isInitial)
        return match.event.seq;
    if (previous?.turn === match.location.turn.turn
        && previous.step === match.location.step.step)
        return match.event.seq;
    return match.location.step.step === 1
        ? match.location.turn.start?.seq ?? match.location.step.start?.seq ?? match.event.seq
        : match.location.step.start?.seq ?? match.event.seq;
}
function stableRequestPromptAnchor(context, match, previous, isInitial) {
    const current = context.current.get('chat');
    return current?.kind === 'system-prompt'
        ? current.anchorSeq
        : requestPromptAnchor(match, previous, isInitial);
}
export function systemMessageDefinition(inspect) {
    return {
        kind: 'system-message',
        target: 'chat',
        match: event => event.type === 'system/message'
            || ('surfaceOp' in event && event.surfaceOp !== 'append')
            ? { id: String(event.seq), role: 'start' }
            : null,
        start: (_context, match, reader) => {
            if (match.event.type === 'assistant/live-chunk')
                throw new Error('system-message requires a durable event');
            return inspect(reader.previous('system-message')?.state, match.event);
        },
        update: context => context.state,
        buildViewNode: (context) => {
            const state = context.state?.introduced;
            const sectioned = state?.update === true && state.message !== undefined;
            if (state === undefined || (state.text === '' && !sectioned)
                || context.start?.event.type !== 'system/message' || context.start.event.surfaceOp !== 'append') {
                const current = context.current.get('chat');
                if (current?.kind !== 'system-prompt')
                    return null;
                return chatNode(context, 'system-prompt', current.anchorSeq, current.data, { visibility: 'hidden' });
            }
            const anchor = state.update ? state.seq : requestPromptAnchor(context.start, undefined, true);
            return chatNode(context, 'system-prompt', anchor, {
                text: state.text,
                ...state.update ? { update: true } : {},
                ...state.update && state.message !== undefined ? { message: state.message } : {},
            });
        },
    };
}
export function requestPromptDefinition(inspect) {
    return {
        kind: 'request-prompt',
        target: 'chat',
        match: event => event.type === 'request/header'
            ? { id: String(event.seq), role: 'start' }
            : null,
        start: (context, match, reader) => {
            if (match.event.type !== 'request/header') {
                throw new Error('request-prompt start requires request/header');
            }
            const previous = reader.previous('request-prompt')?.state;
            const systemContext = reader.previous('system-message');
            const system = systemContext?.state.effective;
            const location = match.location.kind === 'step'
                ? { turn: match.location.turn.turn, step: match.location.step.step }
                : {};
            const inspection = inspect(previous?.prompt, match.event, system);
            const change = inspection.change?.kind;
            const systemEvent = systemContext?.matches[0]?.event;
            const shownByUpdate = system !== undefined
                && systemEvent?.type === 'system/message' && systemEvent.surfaceOp === 'append'
                && (system.update || previous === undefined)
                && system.turn === location.turn
                && system.step === location.step;
            return {
                anchorSeq: stableRequestPromptAnchor(context, match, previous, match.event.data.reason === 'initial'),
                showsPrompt: !shownByUpdate && (previous === undefined
                    || match.event.data.reason !== 'change'
                    || match.event.data.startsSeries === true
                    || change === 'system'
                    || change === 'system-and-tools'),
                ...location,
                ...inspection,
            };
        },
        update: context => context.state,
        buildViewNode: (context) => {
            const state = context.state;
            if (state === undefined)
                return null;
            const current = context.current.get('chat');
            const visible = state.showsPrompt && state.prompt.system !== '';
            if (!visible && current?.kind !== 'system-prompt')
                return null;
            return chatNode(context, 'system-prompt', state.anchorSeq, { text: state.prompt.system }, { visibility: visible ? 'visible' : 'hidden' });
        },
    };
}
export function registerRequestPromptConversationNode(ctx) {
    ctx.uiConversation.events.register(systemMessageDefinition((previous, event) => ctx.uiConversation.inspectSystemPrompt(previous, event)));
    ctx.uiConversation.events.register(requestPromptDefinition((previous, event, system) => ctx.uiConversation.inspectRequestPrompt(previous, event, system)));
}
