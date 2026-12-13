import { MessageFeedbackController, describe } from "./controller.js";
import { FeedbackDialogController } from "./dialog.js";
export class FeedbackSurface {
    ctx;
    sessionId;
    feedback;
    dialog;
    constructor(ctx, sessionId) {
        this.ctx = ctx;
        this.sessionId = sessionId;
        this.feedback = new MessageFeedbackController(ctx.remote.messageFeedback, sessionId);
        this.dialog = new FeedbackDialogController((target, entry) => target.kind === 'message'
            ? this.feedback.rate(target.messageId, target.rating, entry)
            : this.recordSession(entry));
    }
    async recordSession(entry) {
        const carried = await this.ctx.remote.sessionFeedback.record({ sessionId: this.sessionId, ...entry });
        if (!carried.ok)
            return { ok: false, error: { code: carried.error.code, message: carried.error.message } };
        if (carried.value.ok)
            return { ok: true };
        return { ok: false, error: { code: carried.value.error.code, message: describe(carried.value.error.code) } };
    }
    dispose() {
        this.feedback.dispose();
        this.dialog.dispose();
    }
}
