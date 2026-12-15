import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition, RequestPromptInspector, SystemMessageSections, SystemPromptState, SystemPromptInspector } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        'system-prompt': {
            readonly text: string;
            readonly update?: true;
            readonly message?: SystemMessageSections;
        };
    }
}
interface RequestPromptState extends ReturnType<RequestPromptInspector> {
    readonly anchorSeq: number;
    readonly showsPrompt: boolean;
    readonly turn?: number;
    readonly step?: number;
}
export declare function systemMessageDefinition(inspect: SystemPromptInspector): ConversationNodeDefinition<SystemPromptState>;
export declare function requestPromptDefinition(inspect: RequestPromptInspector): ConversationNodeDefinition<RequestPromptState>;
export declare function registerRequestPromptConversationNode(ctx: Context): void;
export {};
