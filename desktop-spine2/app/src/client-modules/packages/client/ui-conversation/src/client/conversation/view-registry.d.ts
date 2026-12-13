import type { ConversationViewDefinition } from "../contract/conversation.js";
import { ConversationDefinitionRegistry } from "./definition-registry.js";
export declare class ConversationViewRegistry extends ConversationDefinitionRegistry<ConversationViewDefinition> {
    register(definition: ConversationViewDefinition): () => void;
}
