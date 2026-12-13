function settlePendingComposer(settle, failureMessage) {
    try {
        settle();
        return Promise.resolve();
    }
    catch (error) {
        return Promise.reject(error instanceof Error
            ? error
            : new Error(failureMessage, { cause: error }));
    }
}
export function planReviewOf(questions) {
    if (questions.length !== 1)
        return undefined;
    const question = questions[0];
    const intent = question.intent;
    if (intent?.kind !== 'plan-review' || question.detail === undefined)
        return undefined;
    if (question.multiSelect === true)
        return undefined;
    const options = question.options ?? [];
    if (options.length > 2)
        return undefined;
    const approve = options.find(option => option.label === intent.approve);
    if (approve === undefined)
        return undefined;
    const decline = options.find(option => option.label !== intent.approve);
    return {
        id: question.id,
        question: question.question,
        plan: question.detail,
        ...(intent.callId === undefined ? {} : { callId: intent.callId }),
        approve,
        ...(decline === undefined ? {} : { decline }),
    };
}
const unnamedQuestionPrefix = Array.from(globalThis.crypto.getRandomValues(new Uint8Array(16)), byte => byte.toString(16).padStart(2, '0')).join('');
let nextQuestionKey = 0;
const rejectionMessages = {
    ASK_ABORTED: 'ask_user_question was aborted before the user answered',
    ASK_CANCELLED: 'the user cancelled ask_user_question',
    ASK_TIMED_OUT: 'ask_user_question timed out before the user answered',
};
function questionError(code) {
    const error = new Error(rejectionMessages[code]);
    error.name = 'UserQuestionError';
    error.code = code;
    return error;
}
export function createWaterfallRequest(deadline, signal, onSettle) {
    const completion = Promise.withResolvers();
    const delegated = Symbol('pending question delegated');
    let settled = false;
    const finish = (settle) => {
        if (settled)
            return;
        settled = true;
        signal?.removeEventListener('abort', onAbort);
        settle();
        onSettle(channel);
    };
    const onAbort = () => {
        finish(() => { completion.reject(questionError('ASK_ABORTED')); });
    };
    const channel = {
        deadline,
        resolve: (answer) => { finish(() => { completion.resolve(answer); }); },
        reject: (code) => { finish(() => { completion.reject(questionError(code)); }); },
        delegate: () => { finish(() => { completion.reject(delegated); }); },
    };
    if (signal !== undefined) {
        signal.addEventListener('abort', onAbort, { once: true });
        if (signal.aborted)
            onAbort();
    }
    return { channel, result: completion.promise, isDelegation: reason => reason === delegated };
}
export class PendingQuestion {
    kind;
    key;
    sessionId;
    questions;
    callId;
    review;
    dismissal;
    #state = 'open';
    #waterfall;
    #rpc;
    #seat;
    #timedWait = false;
    #timer;
    #deadline;
    #remainingMs;
    #focused = false;
    #engaged = false;
    #held = false;
    #closed = false;
    #siblings;
    #listeners = new Set();
    #snapshot;
    constructor(sessionId, questions, callId, siblings, review) {
        this.sessionId = sessionId;
        this.questions = questions;
        this.kind = planReviewOf(questions) === undefined ? 'question' : 'plan-review';
        this.callId = callId;
        this.review = review;
        this.dismissal = callId === undefined ? 'cancel' : 'hide';
        this.#siblings = siblings;
        if (callId === undefined)
            nextQuestionKey += 1;
        this.key = callId === undefined
            ? `question:${unnamedQuestionPrefix}:${String(nextQuestionKey)}`
            : PendingQuestion.keyOf(sessionId, callId);
        this.#snapshot = this.createSnapshot();
    }
    static keyOf(sessionId, callId) {
        return `question:${String(sessionId)}:${callId}`;
    }
    liveKeys() {
        return this.#siblings?.() ?? [this.key];
    }
    subscribe = (listener) => {
        this.#listeners.add(listener);
        return () => { this.#listeners.delete(listener); };
    };
    snapshot = () => this.#snapshot;
    getSnapshot = this.snapshot;
    createSnapshot() {
        const channel = this.#waterfall !== undefined
            ? 'waterfall'
            : this.#state === 'continued' && this.#rpc !== undefined ? 'rpc' : 'none';
        const waitState = this.#state === 'continued'
            ? 'continued'
            : this.#held ? 'waiting'
                : this.#engaged ? 'editing'
                    : this.#focused ? 'focused' : 'counting';
        return {
            state: this.#state,
            waitState,
            countdown: this.#timedWait
                ? {
                    remainingMs: this.#deadline === undefined
                        ? this.#remainingMs ?? 0
                        : Math.max(0, this.#deadline - Date.now()),
                    running: this.#deadline !== undefined,
                }
                : undefined,
            channel,
            closed: this.#closed,
        };
    }
    publish() {
        this.#snapshot = this.createSnapshot();
        this.#reschedule();
        for (const listener of this.#listeners)
            listener();
    }
    #reschedule() {
        const wanted = this.#deadline !== undefined && !this.#closed;
        if (wanted === (this.#timer !== undefined))
            return;
        if (!wanted) {
            clearInterval(this.#timer);
            this.#timer = undefined;
            return;
        }
        this.#timer = setInterval(() => { this.#tick(); }, 1000);
    }
    #tick() {
        const deadline = this.#deadline;
        if (deadline === undefined)
            return;
        if (Date.now() >= deadline) {
            this.timeout();
            return;
        }
        this.publish();
    }
    attachWaterfall(channel) {
        this.#waterfall = channel;
        this.#timedWait = channel.deadline !== undefined;
        if (!this.#held && !this.#engaged) {
            this.#deadline = channel.deadline;
            if (this.#focused && channel.deadline !== undefined) {
                this.#remainingMs = Math.max(0, channel.deadline - Date.now());
                this.#deadline = undefined;
            }
        }
        this.publish();
    }
    detachWaterfall(channel) {
        if (this.#waterfall !== channel)
            return;
        this.#waterfall = undefined;
        this.#timedWait = false;
        this.#deadline = undefined;
        this.publish();
    }
    hasWaterfall() {
        return this.#waterfall !== undefined;
    }
    attachRpc(channel) {
        this.#rpc = channel;
        this.publish();
    }
    attachSeat(seat) {
        this.#seat = seat;
    }
    setState(state) {
        if (this.#state === state)
            return;
        this.#state = state;
        this.publish();
    }
    takeTime() {
        if (this.#held)
            return;
        this.#held = true;
        this.#focused = false;
        this.#remainingMs = undefined;
        this.#deadline = undefined;
        this.publish();
    }
    holdFocus(now = Date.now()) {
        if (this.#held || this.#engaged || this.#focused)
            return;
        this.#remainingMs = this.#deadline === undefined ? undefined : Math.max(0, this.#deadline - now);
        this.#deadline = undefined;
        this.#focused = true;
        this.publish();
    }
    releaseFocus(now = Date.now()) {
        if (!this.#focused)
            return;
        this.#focused = false;
        this.#deadline = this.#timedWait && this.#remainingMs !== undefined ? now + this.#remainingMs : undefined;
        this.#remainingMs = undefined;
        this.publish();
    }
    engage(now = Date.now()) {
        if (this.#held || this.#engaged)
            return;
        if (this.#remainingMs === undefined && this.#deadline !== undefined) {
            this.#remainingMs = Math.max(0, this.#deadline - now);
        }
        this.#engaged = true;
        this.#focused = false;
        this.#deadline = undefined;
        this.publish();
    }
    timeout() {
        if (this.#held || this.#engaged || this.#focused)
            return;
        const channel = this.#waterfall;
        if (channel === undefined)
            return;
        this.#waterfall = undefined;
        this.#timedWait = false;
        this.#deadline = undefined;
        channel.reject('ASK_TIMED_OUT');
        this.publish();
    }
    delegate() {
        this.#waterfall?.delegate();
    }
    close() {
        if (this.#closed)
            return;
        this.#closed = true;
        this.publish();
    }
    answer(answer) {
        const waterfall = this.#waterfall;
        if (waterfall !== undefined) {
            return settlePendingComposer(() => { waterfall.resolve(answer); }, 'pending question settlement failed');
        }
        const rpc = this.#rpc;
        if (this.#state === 'continued' && rpc !== undefined) {
            return rpc.answer(answer).then((accepted) => {
                if (!accepted)
                    throw new Error('this question is no longer answerable');
            });
        }
        return Promise.reject(new Error('no channel accepts an answer yet'));
    }
    dismiss() {
        if (this.dismissal === 'hide') {
            return settlePendingComposer(() => { this.#seat?.hide(); }, 'pending question hide failed');
        }
        const waterfall = this.#waterfall;
        if (waterfall === undefined)
            return Promise.reject(new Error('no channel accepts a cancellation yet'));
        return settlePendingComposer(() => { waterfall.reject('ASK_CANCELLED'); }, 'pending question cancellation failed');
    }
}
