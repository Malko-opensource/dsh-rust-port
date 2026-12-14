import type { UserTextEvaluator, UserTextRule } from "../contract/user-text.js";
import { ConversationDefinitionRegistry } from "./definition-registry.js";
export declare class UserTextRegistry extends ConversationDefinitionRegistry<UserTextRule> {
    private rules;
    private revision;
    register(rule: UserTextRule): () => void;
    createEvaluator(): UserTextEvaluator;
    getSnapshot(): number;
    protected refresh(): void;
}
