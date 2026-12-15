import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationViewNode } from "../contract/conversation.js";
import type { ConversationGroupData, ConversationGroupDefinition } from "../contract/groups.js";
import { ConversationDefinitionRegistry } from "./definition-registry.js";
import type { ConversationViewRegistry } from "./view-registry.js";
export declare class ConversationGroupRegistry extends ConversationDefinitionRegistry<ConversationGroupDefinition> {
    private readonly views;
    constructor(ctx: Context, views: ConversationViewRegistry);
    register<Node extends ConversationViewNode, State, Target extends string>(definition: ConversationGroupDefinition<Node, State, ConversationGroupData<Target>> & {
        readonly target: Target;
    }): () => void;
    forTarget(target: string): ConversationGroupDefinition | undefined;
}
