import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/index.ts";
import { type CollapseTiming, type FoldedReplies, type TranscriptViewMode } from "../chat-settings.js";
export { COLLAPSE_TIMINGS, FOLDED_REPLIES, type CollapseTiming, type FoldedReplies } from "../chat-settings.js";
export interface ChatPresentationPolicy {
    readonly mode: TranscriptViewMode;
    readonly collapseTiming: CollapseTiming;
    readonly foldedReplies: FoldedReplies;
    readonly foldCompletedTurns: boolean;
    readonly stepGrouping: 'collapsed' | 'history' | 'none';
    readonly liveProcessDetail: boolean;
    readonly settledReasoningPreview: boolean;
}
export declare function presentationPolicyFor(mode: TranscriptViewMode, collapseTiming?: CollapseTiming, foldedReplies?: FoldedReplies): ChatPresentationPolicy;
export declare function derivePresentationPolicy(mode: ObservableSnapshot<TranscriptViewMode>, collapseTiming: ObservableSnapshot<CollapseTiming>, foldedReplies: ObservableSnapshot<FoldedReplies>): ObservableSnapshot<ChatPresentationPolicy>;
