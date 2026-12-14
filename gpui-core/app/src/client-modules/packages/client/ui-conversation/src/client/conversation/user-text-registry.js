import { ConversationDefinitionRegistry } from "./definition-registry.js";
import { UserTextDocument } from "./user-text-document.js";
export class UserTextRegistry extends ConversationDefinitionRegistry {
    rules = [];
    revision = 0;
    register(rule) {
        if (rule.id.length === 0)
            throw new Error('user-text rule ID must not be empty');
        if (rule.id === 'text')
            throw new Error('user-text rule "text" is reserved for original text');
        if (!Number.isFinite(rule.order))
            throw new Error(`user-text rule "${rule.id}" order must be finite`);
        return this.registerDefinition(rule.id, rule, `user-text rule "${rule.id}" is already registered`, `uiConversation.userText.register(${JSON.stringify(rule.id)})`);
    }
    createEvaluator() {
        const document = new UserTextDocument();
        return input => document.evaluate(input, this.rules);
    }
    getSnapshot() {
        return this.revision;
    }
    refresh() {
        this.rules = [...this.definitions.values()].sort((a, b) => a.order - b.order || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
        this.revision++;
        super.refresh();
    }
}
