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
let nextApprovalKey = 0;
export class PendingApproval {
    sessionId;
    kind;
    key;
    toolName;
    callId;
    reason;
    displayReason;
    result;
    #resolve;
    #reject;
    #signal;
    #onAbort;
    #delegated = Symbol('pending approval delegated');
    #settled = false;
    constructor(sessionId, request) {
        this.sessionId = sessionId;
        this.kind = 'approval';
        nextApprovalKey += 1;
        this.key = `approval:${String(nextApprovalKey)}`;
        this.toolName = request.toolName;
        this.callId = request.callId;
        this.reason = request.reason;
        this.displayReason = request.displayReason;
        const completion = Promise.withResolvers();
        this.result = completion.promise;
        this.#resolve = completion.resolve;
        this.#reject = completion.reject;
        this.#signal = request.signal;
        if (request.signal === undefined) {
            this.#onAbort = undefined;
            return;
        }
        const onAbort = () => {
            this.abort(request.signal?.reason ?? new Error('approval request was aborted'));
        };
        this.#onAbort = onAbort;
        request.signal.addEventListener('abort', onAbort, { once: true });
        if (request.signal.aborted)
            onAbort();
    }
    get answerable() {
        return !this.#settled;
    }
    answer(outcome) {
        return settlePendingComposer(() => {
            this.finish(() => { this.#resolve(outcome); });
        }, 'pending approval settlement failed');
    }
    delegate() {
        if (this.#settled)
            return;
        this.finish(() => { this.#reject(this.#delegated); });
    }
    isDelegation(reason) {
        return reason === this.#delegated;
    }
    abort(reason) {
        if (this.#settled)
            return;
        this.finish(() => { this.#reject(reason); });
    }
    finish(settle) {
        if (this.#settled)
            throw new Error(`pending approval ${this.key} is already settled`);
        this.#settled = true;
        if (this.#signal !== undefined && this.#onAbort !== undefined) {
            this.#signal.removeEventListener('abort', this.#onAbort);
        }
        settle();
    }
}
