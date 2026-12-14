import type { ConversationMatchHandler, ConversationNodeDefinition, ConversationNodeDefinitionInput } from "../contract/conversation.js";
import { ConversationDefinitionRegistry } from "./definition-registry.js";
export interface ConversationEventRoute {
    readonly definition: ConversationNodeDefinition;
    readonly match: ConversationMatchHandler;
}
export declare class ConversationEventRegistry extends ConversationDefinitionRegistry<ConversationNodeDefinition> {
    private fallback;
    private routes;
    private unrestricted;
    private readonly tables;
    register(definition: ConversationNodeDefinitionInput): () => void;
    registerFallback(input: ConversationNodeDefinitionInput): () => void;
    fallbackEntry(): ConversationNodeDefinition | undefined;
    forEvent(type: string): ReadonlySet<ConversationEventRoute>;
    private resolve;
    protected refresh(): void;
}
