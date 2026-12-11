import { trajectoryNode } from "./trajectory-definition-common.js";
function sameStep(left, right) {
    return left.kind === 'step' && right.kind === 'step'
        && left.turn.turn === right.turn.turn && left.step.step === right.step.step;
}
function trajectorySystemMessageDefinition(inspect) {
    return {
        kind: 'trajectory-system-message',
        target: 'trajectory',
        match: event => event.type === 'system/message'
            || ('surfaceOp' in event && event.surfaceOp !== 'append')
            ? { id: String(event.seq), role: 'start' }
            : null,
        start: (_context, match, reader) => {
            if (match.event.type === 'assistant/live-chunk')
                throw new Error('system-message requires a durable event');
            const prior = reader.previous('trajectory-system-message')?.state;
            const state = inspect(prior, match.event);
            const node = state.effective;
            if (state.uncertain) {
                const header = reader.previous('trajectory-request-header')?.state;
                if (header === undefined)
                    return state;
                return {
                    ...state,
                    header: {
                        seq: match.event.seq, time: match.event.time, location: match.location,
                        prompt: { config: header.prompt.config, system: '', tools: header.prompt.tools },
                    },
                };
            }
            if (node === undefined || node === prior?.effective
                || (state.introduced !== undefined && !state.introduced.update)) {
                return { ...state, ...(prior?.header === undefined ? {} : { header: prior.header }) };
            }
            const header = reader.previous('trajectory-request-header')?.state;
            const systemHeader = prior?.header;
            const previous = systemHeader !== undefined && (header === undefined || systemHeader.seq > header.seq)
                ? systemHeader
                : header;
            if (previous === undefined)
                return state;
            return {
                ...state,
                header: {
                    seq: node.seq,
                    time: node.time,
                    prompt: {
                        config: previous.prompt.config,
                        system: node.text,
                        tools: previous.prompt.tools,
                        ...(node.sections === undefined ? {} : { sections: node.sections }),
                    },
                    change: {
                        seq: node.seq, time: node.time, kind: 'system', previous: previous.prompt,
                        ...(node.rebuilt === true ? { rebuilt: true } : {}),
                        ...(node.message === undefined ? {} : { message: node.message }),
                    },
                    location: match.location,
                },
            };
        },
        update: context => context.state,
        buildViewNode: (context) => {
            const state = context.state;
            if (state?.header !== undefined && state.header.seq === context.start?.event.seq) {
                return trajectoryNode(context, state.header.seq, { kind: 'request-header', header: state.header });
            }
            const prompt = state?.introduced;
            return prompt !== undefined && (prompt.text !== '' || prompt.message !== undefined)
                && context.start?.event.type === 'system/message' && context.start.event.surfaceOp === 'append'
                ? trajectoryNode(context, prompt.seq, { kind: 'system-prompt', prompt })
                : null;
        },
    };
}
function trajectoryRequestHeaderDefinition(inspect) {
    return {
        kind: 'trajectory-request-header',
        target: 'trajectory',
        match: event => event.type === 'request/header'
            ? { id: String(event.seq), role: 'start' }
            : null,
        start: (_context, match, reader) => {
            if (match.event.type !== 'request/header') {
                throw new Error('trajectory-request-header start requires request/header');
            }
            const header = reader.previous('trajectory-request-header')?.state;
            const state = reader.previous('trajectory-system-message')?.state;
            const pending = state?.header !== undefined && (header === undefined || state.header.seq > header.seq)
                ? state.header
                : undefined;
            const previous = pending?.prompt ?? header?.prompt;
            const system = state?.effective;
            const inspection = inspect(previous, match.event, system);
            const { prompt } = inspection;
            let change = inspection.change;
            if (change === undefined) {
                change = pending?.change;
            }
            else if (change.kind === 'tools' && pending?.change !== undefined && sameStep(pending.location, match.location)) {
                change = { ...pending.change, kind: 'system-and-tools' };
            }
            return {
                seq: match.event.seq,
                time: match.event.time,
                prompt,
                location: match.location,
                ...(change === undefined ? {} : { change }),
            };
        },
        update: context => context.state,
        buildViewNode: context => context.state === undefined
            ? null
            : trajectoryNode(context, context.state.seq, {
                kind: 'request-header',
                header: context.state,
            }),
    };
}
export function registerTrajectoryRequestHeaderDefinition(ctx) {
    ctx.uiConversation.events.register(trajectorySystemMessageDefinition((previous, event) => ctx.uiConversation.inspectSystemPrompt(previous, event)));
    ctx.uiConversation.events.register(trajectoryRequestHeaderDefinition((previous, event, system) => ctx.uiConversation.inspectRequestPrompt(previous, event, system)));
}
