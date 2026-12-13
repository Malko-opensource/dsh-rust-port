import z from "../../../../../ported/vendor/schemastery/src/index.js";
export const CHAT_SETTINGS_NAMESPACE = 'ui-chat';
export const TRANSCRIPT_VIEW_FIELD = 'transcriptView';
export const COLLAPSE_TIMING_FIELD = 'collapseTiming';
export const COLLAPSE_TIMINGS = ['completion', 'next-input'];
export const DEFAULT_COLLAPSE_TIMING = 'completion';
export const FOLDED_REPLIES_FIELD = 'foldedReplies';
export const FOLDED_REPLIES = ['all', 'final'];
export const DEFAULT_FOLDED_REPLIES = 'all';
export const TRANSCRIPT_VIEW_MODES = ['compact', 'standard', 'detailed', 'verbose'];
export const LEGACY_TRANSCRIPT_VIEW_MODE = 'normal';
export const LEGACY_EXPANDED_TRANSCRIPT_VIEW_MODE = 'expanded';
const TRANSCRIPT_VIEW_SETTING_VALUES = [
    ...TRANSCRIPT_VIEW_MODES, LEGACY_TRANSCRIPT_VIEW_MODE, LEGACY_EXPANDED_TRANSCRIPT_VIEW_MODE,
];
export const DEFAULT_TRANSCRIPT_VIEW_MODE = 'detailed';
export const PERFORMANCE_USAGE_MODES = ['compact', 'detailed'];
export const DEFAULT_PERFORMANCE_USAGE = 'detailed';
export const DEFAULT_LINK_OPENING = 'sidebar';
export const ChatSettingsFields = {
    [COLLAPSE_TIMING_FIELD]: z.union([...COLLAPSE_TIMINGS]).default(DEFAULT_COLLAPSE_TIMING),
    [FOLDED_REPLIES_FIELD]: z.union([...FOLDED_REPLIES]).default(DEFAULT_FOLDED_REPLIES),
    linkOpening: z.union(['sidebar', 'new-tab']).default(DEFAULT_LINK_OPENING),
    performanceUsage: z.union([...PERFORMANCE_USAGE_MODES]).default(DEFAULT_PERFORMANCE_USAGE),
    [TRANSCRIPT_VIEW_FIELD]: z.union([...TRANSCRIPT_VIEW_SETTING_VALUES]).loose(),
};
export const ChatSettingsSchema = z.object(ChatSettingsFields);
