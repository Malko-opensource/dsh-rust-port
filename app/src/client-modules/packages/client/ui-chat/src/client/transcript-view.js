import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { COLLAPSE_TIMING_FIELD, DEFAULT_COLLAPSE_TIMING, DEFAULT_FOLDED_REPLIES, FOLDED_REPLIES_FIELD, DEFAULT_TRANSCRIPT_VIEW_MODE, LEGACY_TRANSCRIPT_VIEW_MODE, LEGACY_EXPANDED_TRANSCRIPT_VIEW_MODE, TRANSCRIPT_VIEW_FIELD, } from "../chat-settings.js";
export class TranscriptViewPolicy {
    host;
    defaultMode;
    unsubscribe;
    mode;
    collapseTiming = createSnapshotStore(DEFAULT_COLLAPSE_TIMING);
    foldedReplies = createSnapshotStore(DEFAULT_FOLDED_REPLIES);
    constructor(host, defaultMode = DEFAULT_TRANSCRIPT_VIEW_MODE) {
        this.host = host;
        this.defaultMode = defaultMode;
        this.mode = createSnapshotStore(defaultMode);
        this.unsubscribe = host.subscribe(() => { this.adopt(); });
        this.adopt();
    }
    dispose() { this.unsubscribe(); }
    setMode(mode) {
        if (this.mode.getSnapshot() === mode)
            return;
        this.mode.set(mode);
        void this.host.set(TRANSCRIPT_VIEW_FIELD, mode);
    }
    setCollapseTiming(timing) {
        if (this.collapseTiming.getSnapshot() === timing)
            return;
        this.collapseTiming.set(timing);
        void this.host.set(COLLAPSE_TIMING_FIELD, timing);
    }
    setFoldedReplies(replies) {
        if (this.foldedReplies.getSnapshot() === replies)
            return;
        this.foldedReplies.set(replies);
        void this.host.set(FOLDED_REPLIES_FIELD, replies);
    }
    adopt() {
        const section = this.host.getSnapshot().value;
        if (section === undefined)
            return;
        const saved = section.transcriptView;
        const mode = saved === LEGACY_TRANSCRIPT_VIEW_MODE || saved === LEGACY_EXPANDED_TRANSCRIPT_VIEW_MODE
            ? 'detailed' : saved ?? this.defaultMode;
        if (this.mode.getSnapshot() !== mode)
            this.mode.set(mode);
        const timing = section.collapseTiming ?? DEFAULT_COLLAPSE_TIMING;
        if (this.collapseTiming.getSnapshot() !== timing)
            this.collapseTiming.set(timing);
        const replies = section.foldedReplies ?? DEFAULT_FOLDED_REPLIES;
        if (this.foldedReplies.getSnapshot() !== replies)
            this.foldedReplies.set(replies);
    }
}
