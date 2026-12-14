import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
export type TextInteractionTrigger = 'selection' | 'contextmenu';
export interface TextInteractionGesture {
    readonly trigger: TextInteractionTrigger;
    readonly hasSelection: boolean;
    readonly readText: () => string | null;
    readonly preventDefault: () => void;
}
export interface TextInteractionRequest extends TextInteractionGesture {
    readonly sessionId: SessionId;
    readonly open: () => void;
}
export interface TextInteractionDefinition {
    readonly id: string;
    readonly onInteraction: (request: TextInteractionRequest) => void;
}
export interface TextInteractionSurface {
    readonly trigger: TextInteractionTrigger;
    readonly dismiss: () => void;
    readonly readText: () => string | null;
    readonly clearSelection: () => void;
}
