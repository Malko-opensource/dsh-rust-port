import { ConversationDefinitionRegistry } from "./definition-registry.js";
export class ConversationViewRegistry extends ConversationDefinitionRegistry {
    register(definition) {
        return this.registerDefinition(definition.target, definition, `conversation view target "${definition.target}" is already registered`, `uiConversation.views.register(${JSON.stringify(definition.target)})`);
    }
}
