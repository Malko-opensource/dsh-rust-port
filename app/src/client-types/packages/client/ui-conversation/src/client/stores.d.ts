import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ConversationFocus, ConversationStoreState, ConversationViewRequest } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/views.js";
import type { DraftInput, DraftSnapshot } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/draft-editor.js";
type ConversationActions = {
    setDraft: (draft: ConversationStoreState, text: DraftInput) => void;
    setView: (draft: ConversationStoreState, view: string) => void;
    openView: (draft: ConversationStoreState, view: string, focus: ConversationFocus) => void;
    completeViewRequest: (draft: ConversationStoreState) => void;
};
export declare function createConversationStore(): EngineStoreHandle<ConversationStoreState, ConversationActions>;
export declare function restoredViewRequest(request: unknown): ConversationViewRequest | null;
export declare function readConversationDraft(sessionId: SessionId): DraftSnapshot;
export declare function readConversationViewPreference(sessionId: SessionId): string | null;
export {};
