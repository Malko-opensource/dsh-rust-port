import { isAppendSurfaceEvent } from "../../../../core/session/src/surface.js";
function isRecord(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
export function replyPairsOf(text) {
    let value;
    try {
        value = JSON.parse(text);
    }
    catch (error) {
        void error;
        return { questions: [], answers: [] };
    }
    if (!isRecord(value) || !Array.isArray(value.questions)) {
        return { questions: [], answers: [] };
    }
    const questions = [];
    for (const question of value.questions) {
        if (!isRecord(question) || typeof question.id !== 'string' || typeof question.question !== 'string')
            continue;
        questions.push({
            id: question.id,
            question: question.question,
            ...(typeof question.header === 'string' ? { header: question.header } : {}),
        });
    }
    const answers = [];
    for (const answer of Array.isArray(value.answers) ? value.answers : []) {
        if (!isRecord(answer) || typeof answer.id !== 'string' || !Array.isArray(answer.selected))
            continue;
        answers.push({
            id: answer.id,
            selected: answer.selected.filter((item) => typeof item === 'string'),
            ...(typeof answer.custom === 'string' ? { custom: answer.custom } : {}),
        });
    }
    return { questions, answers };
}
export function replyAnswerValues(data, id) {
    const answer = data.answers.find(item => item.id === id);
    const custom = answer?.custom?.trim() ?? '';
    return [...(answer?.selected ?? []), ...(custom === '' ? [] : [custom])];
}
export function replyClipboardText(data, t) {
    if (data.questions.length === 0)
        return data.text;
    return data.questions.map((question) => {
        const values = replyAnswerValues(data, question.id);
        const heading = question.header && question.header !== question.question
            ? `${question.header} — ${question.question}`
            : question.question;
        const answer = values.length === 0
            ? t('reply.skipped')
            : `${t('reply.answerLabel')}${values.join(', ')}`;
        return `${heading}\n${answer}`;
    }).join('\n\n');
}
function replySource(event) {
    const source = event.data.source;
    return isRecord(source) && source.kind === 'user-question-reply'
        && typeof source.callId === 'string' && source.outcome === 'answered'
        ? { callId: source.callId, outcome: 'answered' }
        : null;
}
function jsonRecord(text) {
    try {
        const value = JSON.parse(text);
        return isRecord(value) ? value : null;
    }
    catch (error) {
        void error;
        return null;
    }
}
function callQuestions(value) {
    if (!isRecord(value) || !Array.isArray(value.questions) || value.questions.length === 0)
        return null;
    const ids = new Set();
    const questions = [];
    for (const question of value.questions) {
        if (!isRecord(question) || typeof question.id !== 'string' || typeof question.question !== 'string'
            || ids.has(question.id) || (isRecord(question.intent) && question.intent.kind === 'plan-review'))
            return null;
        ids.add(question.id);
        questions.push({
            id: question.id,
            question: question.question,
            ...(typeof question.header === 'string' ? { header: question.header } : {}),
        });
    }
    return questions;
}
function resultReply(questions, event) {
    const result = event.type === 'tool/result' ? event.data.message : event.data;
    if (result.isError === true)
        return undefined;
    const content = result.content;
    if (content.length !== 1 || content[0]?.type !== 'text')
        return undefined;
    const text = content[0].text;
    const value = jsonRecord(text);
    if (value === null || value.pending === true || !Array.isArray(value.answers)
        || value.answers.length !== questions.length)
        return undefined;
    const ids = new Set(questions.map(question => question.id));
    const answers = [];
    for (const answer of value.answers) {
        if (!isRecord(answer) || typeof answer.id !== 'string' || !ids.delete(answer.id)
            || !Array.isArray(answer.selected) || !answer.selected.every(item => typeof item === 'string')
            || (answer.custom !== undefined && typeof answer.custom !== 'string'))
            return undefined;
        answers.push({ id: answer.id, selected: answer.selected,
            ...(answer.custom === undefined ? {} : { custom: answer.custom }) });
    }
    return { seq: event.seq, time: event.time, callId: String(event.type === 'tool/result' ? event.data.message.source.callId : event.data.subCallId),
        outcome: 'answered', questions, answers, text };
}
export const answeredQuestionDefinition = {
    kind: 'answered-user-question',
    target: 'chat',
    match: (event) => {
        if (event.type === 'tool/call' && event.data.name === 'ask_user_question') {
            return { id: String(event.data.callId), role: 'start' };
        }
        if (event.type === 'tool/ptc-dispatch-start' && event.data.name === 'ask_user_question') {
            return { id: String(event.data.subCallId), role: 'start' };
        }
        if (event.type === 'tool/ptc-dispatch' && event.data.name === 'ask_user_question') {
            return { id: String(event.data.subCallId), role: 'update' };
        }
        if (event.type === 'tool/result' && isAppendSurfaceEvent(event)) {
            return { id: String(event.data.message.source.callId), role: 'update' };
        }
        return null;
    },
    start: (_context, match) => {
        const event = match.event;
        if (event.type !== 'tool/call' && event.type !== 'tool/ptc-dispatch-start') {
            throw new Error('answered-user-question requires tool/call or tool/ptc-dispatch-start');
        }
        return { questions: callQuestions(event.type === 'tool/call' ? jsonRecord(event.data.arguments) : event.data.arguments), reply: undefined };
    },
    update: (context, match) => {
        if ((match.event.type !== 'tool/result' && match.event.type !== 'tool/ptc-dispatch') || context.state.questions === null)
            return context.state;
        return { ...context.state, reply: resultReply(context.state.questions, match.event) };
    },
    buildViewNode: (context) => {
        const reply = context.state?.reply;
        if (reply === undefined) {
            const current = context.current.get('chat');
            return current == null ? null : { ...current, visibility: 'hidden' };
        }
        const { seq, ...data } = reply;
        return {
            key: context.key, id: context.id, kind: 'question-reply', target: 'chat',
            anchorSeq: seq, location: context.start?.location ?? { kind: 'unresolved' },
            groupTree: 'turn', visibility: 'visible', data,
        };
    },
};
export const questionReplyDefinition = {
    kind: 'user-question-reply',
    target: 'chat',
    match: (event) => {
        if (event.type !== 'user/message' || !isAppendSurfaceEvent(event))
            return null;
        return replySource(event) === null ? null : { id: String(event.data.id), role: 'start', exclusive: true };
    },
    start: (_context, match) => {
        if (match.event.type !== 'user/message')
            throw new Error('user-question-reply start requires user/message');
        const event = match.event;
        const block = event.data.content.find(item => item.type === 'text');
        const text = block?.text ?? '';
        const source = replySource(event);
        if (source === null)
            throw new Error('user-question-reply start requires a reply source');
        return {
            seq: event.seq,
            time: event.time,
            callId: source.callId,
            outcome: source.outcome,
            text,
            ...replyPairsOf(text),
        };
    },
    update: context => context.state,
    buildViewNode: (context) => {
        if (context.state === undefined)
            return null;
        const { seq, ...data } = context.state;
        const location = context.start?.location ?? { kind: 'unresolved' };
        return {
            key: context.key,
            kind: 'question-reply',
            id: context.id,
            target: 'chat',
            anchorSeq: seq,
            location,
            groupTree: location.kind === 'step' && location.step.step === 1 ? 'exchange' : 'input',
            visibility: 'visible',
            data,
        };
    },
};
