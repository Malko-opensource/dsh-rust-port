import { ConversationDefinitionRegistry } from "./definition-registry.js";
export class ConversationGroupRegistry extends ConversationDefinitionRegistry {
    views;
    constructor(ctx, views) {
        super(ctx);
        this.views = views;
    }
    register(definition) {
        if (!this.views.entries().some(view => view.target === definition.target)) {
            throw new Error(`conversation group target "${definition.target}" is not registered`);
        }
        return this.registerDefinition(definition.target, definition, `conversation group target "${definition.target}" is already registered`, `uiConversation.groups.register(${JSON.stringify(definition.target)})`);
    }
    forTarget(target) {
        return this.definitions.get(target);
    }
}
