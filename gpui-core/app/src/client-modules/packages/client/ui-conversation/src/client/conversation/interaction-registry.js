import { ConversationDefinitionRegistry } from "./definition-registry.js";
export class ConversationInteractionRegistry extends ConversationDefinitionRegistry {
    ids = [];
    register(definition) {
        if (definition.id === '')
            throw new Error('text interaction ID must not be empty');
        return this.registerDefinition(definition.id, definition, `Duplicate text interaction: ${definition.id}`, `uiConversation.interactions.register(${JSON.stringify(definition.id)})`);
    }
    dispatch(sessionId, gesture) {
        for (const definition of this.entries()) {
            const state = { opened: false };
            let dispatching = true;
            try {
                definition.onInteraction({
                    ...gesture, sessionId,
                    open: () => { if (dispatching)
                        state.opened = true; },
                    preventDefault: () => { if (dispatching)
                        gesture.preventDefault(); },
                });
            }
            finally {
                dispatching = false;
            }
            if (state.opened)
                return definition.id;
        }
        return null;
    }
    getSnapshot() {
        return this.ids;
    }
    refresh() {
        this.ids = [...this.definitions.keys()];
        super.refresh();
    }
}
