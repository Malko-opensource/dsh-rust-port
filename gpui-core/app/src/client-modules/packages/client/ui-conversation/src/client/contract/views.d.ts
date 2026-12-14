import type { DraftInput } from "./draft-editor.js";
export interface ViewTab {
    id: string;
    label: string;
}
export interface ConversationFocusMap {
    'tool-call': {
        readonly callId: string;
    };
    'request': {
        readonly turn: number;
        readonly step: number;
    };
}
export type ConversationFocusKind = keyof ConversationFocusMap;
export type ConversationFocus = {
    [K in ConversationFocusKind]: {
        readonly kind: K;
    } & ConversationFocusMap[K];
}[ConversationFocusKind];
export interface ConversationViewRequest {
    readonly view: string;
    readonly focus: ConversationFocus;
}
export interface ConversationStoreState {
    draft: DraftInput;
    view: string | null;
    viewRequest: ConversationViewRequest | null;
}
