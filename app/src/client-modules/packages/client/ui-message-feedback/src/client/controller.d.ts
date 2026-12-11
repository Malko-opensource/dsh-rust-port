import type { HostObservable } from "../../../ui-slots/src/client/index.js";
import type { ClientRemote, MessageId } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { FeedbackRecord } from "../../../../../../gateway/declarations/packages/feedback/command-feedback/src/types.js";
import type { MessageFeedbackItem, MessageFeedbackRating } from "../../../../../../gateway/declarations/packages/feedback/message-feedback/src/types.js";
export type MessageFeedbackStatus = 'cold' | 'loading' | 'ready' | 'error';
export interface MessageFeedbackView {
    status: MessageFeedbackStatus;
    items: ReadonlyMap<MessageId, MessageFeedbackItem>;
    error: string | null;
}
export interface MessageFeedbackActionFailure {
    ok: false;
    error: {
        code: string;
        message: string;
    };
}
export type MessageFeedbackActionResult = {
    ok: true;
} | MessageFeedbackActionFailure;
export declare function describe(code: string): string;
export declare class MessageFeedbackController implements HostObservable<MessageFeedbackView> {
    private readonly remote;
    private readonly sessionId;
    private view;
    private readonly listeners;
    private loadPromise;
    private operationTail;
    private disposed;
    constructor(remote: ClientRemote['messageFeedback'], sessionId: SessionId);
    getSnapshot: () => MessageFeedbackView;
    subscribe: (listener: () => void) => (() => void);
    ensure(): Promise<MessageFeedbackActionResult>;
    refresh(): Promise<MessageFeedbackActionResult>;
    resync(): Promise<MessageFeedbackActionResult>;
    rate(messageId: MessageId, rating: MessageFeedbackRating, entry?: FeedbackRecord): Promise<MessageFeedbackActionResult>;
    retract(messageId: MessageId, rating: MessageFeedbackRating): Promise<MessageFeedbackActionResult>;
    private putCommitted;
    private deleteCommitted;
    dispose(): void;
    private load;
    private mutate;
    private commit;
    private publish;
}
