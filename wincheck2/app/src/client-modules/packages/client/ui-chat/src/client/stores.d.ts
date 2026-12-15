import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { ChatStoreState, TurnProcessViewEntry } from "../../../../../../ported/packages/client/ui-chat/src/client/contract/store.ts";
import type { TurnProcessSpec } from "./contract/turn-process.js";
type ChatActions = {
    setTurnProcessOpen: (draft: ChatStoreState, turn: number, answerStep: number, open: boolean) => void;
};
export declare function storedTurnProcessEntry(state: Readonly<ChatStoreState>, turn: number): Readonly<TurnProcessViewEntry> | undefined;
export declare function turnProcessOpen(state: Readonly<ChatStoreState>, spec: Pick<TurnProcessSpec, 'turn' | 'answerStep'>, defaultOpen: boolean): boolean;
export declare function createChatStore(): EngineStoreHandle<ChatStoreState, ChatActions>;
export {};
