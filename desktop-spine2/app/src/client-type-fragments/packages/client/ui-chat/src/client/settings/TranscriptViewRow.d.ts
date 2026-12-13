/// <reference types="react" preserve="true" />
import type { SnapshotStore } from "../../../../../../../ported/packages/client/store/src/client/index.ts";
import type { InjectFace, PropsLocale, PropsRuntime } from "../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import { type TranscriptViewMode } from "../../../../../../../client-modules/packages/client/ui-chat/src/chat-settings.js";
import type { CollapseTiming, FoldedReplies } from "../../../../../../../client-modules/packages/client/ui-chat/src/chat-settings.js";
export interface TranscriptViewRowInjected {
    hooks: {
        /** Persisted work-details preference bound as useTranscriptView. */
        transcriptView: SnapshotStore<TranscriptViewMode>;
        /** Persisted collapse timing bound as useCollapseTiming. */
        collapseTiming: SnapshotStore<CollapseTiming>;
        /** Persisted folded-reply choice bound as useFoldedReplies. */
        foldedReplies: SnapshotStore<FoldedReplies>;
    };
    /** Change the work-details presentation. */
    setTranscriptView: (mode: TranscriptViewMode) => void;
    /** Persist collapse timing independently of the work-details mode. */
    setCollapseTiming: (timing: CollapseTiming) => void;
    /** Persist which Assistant replies stay visible in a folded Turn. */
    setFoldedReplies: (replies: FoldedReplies) => void;
}
export type TranscriptViewRowProps = PropsRuntime<'settings.general.group.display.item'> & PropsLocale<'chat'> & InjectFace<TranscriptViewRowInjected>;
export {};
