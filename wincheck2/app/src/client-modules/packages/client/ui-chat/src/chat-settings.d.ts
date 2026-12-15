import z from "../../../../../gateway/declarations/vendor/schemastery/src/index.js";
export declare const CHAT_SETTINGS_NAMESPACE = "ui-chat";
export declare const TRANSCRIPT_VIEW_FIELD = "transcriptView";
export declare const COLLAPSE_TIMING_FIELD = "collapseTiming";
export declare const COLLAPSE_TIMINGS: readonly ["completion", "next-input"];
export type CollapseTiming = typeof COLLAPSE_TIMINGS[number];
export declare const DEFAULT_COLLAPSE_TIMING: CollapseTiming;
export declare const FOLDED_REPLIES_FIELD = "foldedReplies";
export declare const FOLDED_REPLIES: readonly ["all", "final"];
export type FoldedReplies = typeof FOLDED_REPLIES[number];
export declare const DEFAULT_FOLDED_REPLIES: FoldedReplies;
export declare const TRANSCRIPT_VIEW_MODES: readonly ["compact", "standard", "detailed", "verbose"];
export type TranscriptViewMode = typeof TRANSCRIPT_VIEW_MODES[number];
export declare const LEGACY_TRANSCRIPT_VIEW_MODE = "normal";
export declare const LEGACY_EXPANDED_TRANSCRIPT_VIEW_MODE = "expanded";
export declare const DEFAULT_TRANSCRIPT_VIEW_MODE: TranscriptViewMode;
export declare const PERFORMANCE_USAGE_MODES: readonly ["compact", "detailed"];
export type PerformanceUsageMode = typeof PERFORMANCE_USAGE_MODES[number];
export declare const DEFAULT_PERFORMANCE_USAGE: PerformanceUsageMode;
export type LinkOpening = 'sidebar' | 'new-tab';
export declare const DEFAULT_LINK_OPENING: LinkOpening;
export interface ChatSettings {
    transcriptView?: TranscriptViewMode | typeof LEGACY_TRANSCRIPT_VIEW_MODE | typeof LEGACY_EXPANDED_TRANSCRIPT_VIEW_MODE | null;
    collapseTiming?: CollapseTiming;
    foldedReplies?: FoldedReplies;
    performanceUsage: PerformanceUsageMode;
    linkOpening: LinkOpening;
}
export declare const ChatSettingsFields: {
    collapseTiming: z<"completion" | "next-input", "completion" | "next-input", "defined">;
    foldedReplies: z<"all" | "final", "all" | "final", "defined">;
    linkOpening: z<"sidebar" | "new-tab", "sidebar" | "new-tab", "defined">;
    performanceUsage: z<"compact" | "detailed", "compact" | "detailed", "defined">;
    transcriptView: z<"normal" | "standard" | "expanded" | "compact" | "detailed" | "verbose", "normal" | "standard" | "expanded" | "compact" | "detailed" | "verbose", "plain">;
};
export declare const ChatSettingsSchema: z<Schemastery.ObjectS<NoInfer<{
    collapseTiming: z<"completion" | "next-input", "completion" | "next-input", "defined">;
    foldedReplies: z<"all" | "final", "all" | "final", "defined">;
    linkOpening: z<"sidebar" | "new-tab", "sidebar" | "new-tab", "defined">;
    performanceUsage: z<"compact" | "detailed", "compact" | "detailed", "defined">;
    transcriptView: z<"normal" | "standard" | "expanded" | "compact" | "detailed" | "verbose", "normal" | "standard" | "expanded" | "compact" | "detailed" | "verbose", "plain">;
}>>, Schemastery.ObjectT<NoInfer<{
    collapseTiming: z<"completion" | "next-input", "completion" | "next-input", "defined">;
    foldedReplies: z<"all" | "final", "all" | "final", "defined">;
    linkOpening: z<"sidebar" | "new-tab", "sidebar" | "new-tab", "defined">;
    performanceUsage: z<"compact" | "detailed", "compact" | "detailed", "defined">;
    transcriptView: z<"normal" | "standard" | "expanded" | "compact" | "detailed" | "verbose", "normal" | "standard" | "expanded" | "compact" | "detailed" | "verbose", "plain">;
}>>, "plain">;
