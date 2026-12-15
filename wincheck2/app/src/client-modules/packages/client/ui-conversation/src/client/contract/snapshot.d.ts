import type { SessionSnapshot } from "../../../../../../../client-types/packages/api/session-controller/src/client/index.js";
import type { ConversationViewSnapshotStore } from "./conversation.js";
export interface ConversationSnapshot {
    readonly views: ConversationViewSnapshotStore;
    readonly activeTargets: ReadonlySet<string>;
}
export declare const EMPTY_CONVERSATION_SNAPSHOT: ConversationSnapshot;
export type ConversationPhase = 'blank' | 'engaging' | 'active';
export declare function conversationPhase(session: SessionSnapshot, conversation: ConversationSnapshot): ConversationPhase;
