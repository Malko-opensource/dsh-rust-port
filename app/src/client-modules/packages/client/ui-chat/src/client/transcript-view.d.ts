import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { ConfigForm } from "../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
import type { CollapseTiming, FoldedReplies } from "./presentation-policy.js";
import { type ChatSettings, type TranscriptViewMode } from "../chat-settings.js";
export declare class TranscriptViewPolicy {
    private readonly host;
    private readonly defaultMode;
    private readonly unsubscribe;
    readonly mode: SnapshotStore<TranscriptViewMode>;
    readonly collapseTiming: SnapshotStore<CollapseTiming>;
    readonly foldedReplies: SnapshotStore<FoldedReplies>;
    constructor(host: ConfigForm<ChatSettings>, defaultMode?: TranscriptViewMode);
    dispose(): void;
    setMode(mode: TranscriptViewMode): void;
    setCollapseTiming(timing: CollapseTiming): void;
    setFoldedReplies(replies: FoldedReplies): void;
    private adopt;
}
