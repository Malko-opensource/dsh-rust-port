import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import { MessageFeedbackController } from "./controller.js";
import { FeedbackDialogController } from "./dialog.js";
export declare class FeedbackSurface {
    private readonly ctx;
    private readonly sessionId;
    readonly feedback: MessageFeedbackController;
    readonly dialog: FeedbackDialogController;
    constructor(ctx: ClientContext, sessionId: SessionId);
    private recordSession;
    dispose(): void;
}
