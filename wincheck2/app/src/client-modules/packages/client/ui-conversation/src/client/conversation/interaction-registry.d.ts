import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { TextInteractionDefinition, TextInteractionGesture } from "../contract/text-interaction.js";
import { ConversationDefinitionRegistry } from "./definition-registry.js";
export declare class ConversationInteractionRegistry extends ConversationDefinitionRegistry<TextInteractionDefinition> {
    private ids;
    register(definition: TextInteractionDefinition): () => void;
    dispatch(sessionId: SessionId, gesture: TextInteractionGesture): string | null;
    getSnapshot(): readonly string[];
    protected refresh(): void;
}
