import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { MessageId } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { FeedbackCategory, FeedbackRecord } from "../../../../../../gateway/declarations/packages/feedback/command-feedback/src/types.js";
import type { MessageFeedbackRating } from "../../../../../../gateway/declarations/packages/feedback/message-feedback/src/types.js";
import type { MessageFeedbackActionResult } from "./controller.js";
export type FeedbackDialogTarget = {
    readonly kind: 'session';
} | {
    readonly kind: 'message';
    readonly messageId: MessageId;
    readonly rating: MessageFeedbackRating;
};
export interface FeedbackDialogState {
    readonly target: FeedbackDialogTarget | null;
    readonly category: FeedbackCategory | null;
    readonly text: string;
    readonly submitting: boolean;
    readonly failure: string | null;
    readonly toast: number;
}
export type FeedbackSubmit = (target: FeedbackDialogTarget, entry: FeedbackRecord) => Promise<MessageFeedbackActionResult>;
export declare class FeedbackDialogController {
    private readonly submit;
    readonly state: SnapshotStore<FeedbackDialogState>;
    private generation;
    private toastSeq;
    constructor(submit: FeedbackSubmit);
    open(target: FeedbackDialogTarget): void;
    dismiss(): void;
    edit(draft: Partial<Pick<FeedbackDialogState, 'category' | 'text'>>): void;
    submitDraft(): Promise<void>;
    dismissFailure(): void;
    private acknowledge;
    dismissToast(seq: number): void;
    dispose(): void;
}
