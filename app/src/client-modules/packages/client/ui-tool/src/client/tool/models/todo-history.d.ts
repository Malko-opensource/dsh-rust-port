import type {} from "../../../../../../../../client-types/packages/core/tool-registry-ptc/src/types.js";
export {};
import type { Context } from "../../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition, ConversationViewDefinition, ConversationViewNode, TodoItem } from "../../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
export interface TodoBaseline {
    readonly todos: readonly TodoItem[] | undefined;
}
export interface TodoHistory {
    get(callId: string): TodoBaseline | undefined;
}
declare module "../../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface ConversationViewSnapshotMap {
        'tool-todo-history': TodoHistory;
    }
}
export declare const todoWriteDefinition: ConversationNodeDefinition<readonly TodoItem[]>;
export declare const todoCallDefinition: ConversationNodeDefinition<TodoBaseline>;
interface TodoHistoryNode extends ConversationViewNode {
    readonly data: TodoBaseline;
}
export declare const todoHistoryView: ConversationViewDefinition<TodoHistoryNode, TodoHistory>;
export declare function registerTodoHistory(ctx: Context): void;
export {};
