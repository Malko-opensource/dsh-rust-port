import { DEFAULT_FOLDED_REPLIES } from "../chat-settings.js";
export { COLLAPSE_TIMINGS, FOLDED_REPLIES } from "../chat-settings.js";
const POLICIES = {
    compact: {
        mode: 'compact',
        foldCompletedTurns: true,
        stepGrouping: 'collapsed',
        liveProcessDetail: false,
        settledReasoningPreview: false,
    },
    standard: {
        mode: 'standard',
        foldCompletedTurns: true,
        stepGrouping: 'collapsed',
        liveProcessDetail: true,
        settledReasoningPreview: true,
    },
    detailed: {
        mode: 'detailed',
        foldCompletedTurns: true,
        stepGrouping: 'history',
        liveProcessDetail: true,
        settledReasoningPreview: true,
    },
    verbose: {
        mode: 'verbose',
        foldCompletedTurns: false,
        stepGrouping: 'none',
        liveProcessDetail: false,
        settledReasoningPreview: true,
    },
};
function withTiming(collapseTiming, foldedReplies) {
    return {
        compact: { ...POLICIES.compact, collapseTiming, foldedReplies },
        standard: { ...POLICIES.standard, collapseTiming, foldedReplies },
        detailed: { ...POLICIES.detailed, collapseTiming, foldedReplies },
        verbose: { ...POLICIES.verbose, collapseTiming, foldedReplies },
    };
}
const TIMING_POLICIES = {
    completion: { all: withTiming('completion', 'all'), final: withTiming('completion', 'final') },
    'next-input': { all: withTiming('next-input', 'all'), final: withTiming('next-input', 'final') },
};
export function presentationPolicyFor(mode, collapseTiming = 'completion', foldedReplies = DEFAULT_FOLDED_REPLIES) {
    return TIMING_POLICIES[collapseTiming][foldedReplies][mode];
}
export function derivePresentationPolicy(mode, collapseTiming, foldedReplies) {
    return {
        getSnapshot: () => presentationPolicyFor(mode.getSnapshot(), collapseTiming.getSnapshot(), foldedReplies.getSnapshot()),
        subscribe: (listener) => {
            const unsubscribeMode = mode.subscribe(listener);
            const unsubscribeTiming = collapseTiming.subscribe(listener);
            const unsubscribeReplies = foldedReplies.subscribe(listener);
            return () => { unsubscribeMode(); unsubscribeTiming(); unsubscribeReplies(); };
        },
    };
}
