export class FrameDiscardedError extends Error {
    reason;
    constructor(reason) {
        super(reason === 'closed' ? 'Native channel closed.'
            : reason === 'lost' ? 'Native channel lost.' : 'Native frame wait cancelled.');
        this.reason = reason;
        this.name = 'FrameDiscardedError';
    }
}
export class FrameFailureError extends Error {
    source;
    constructor(source, message) {
        super(message);
        this.source = source;
        this.name = 'FrameFailureError';
    }
}
