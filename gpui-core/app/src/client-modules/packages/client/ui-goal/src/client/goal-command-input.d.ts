import type { SessionEvent } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { CommandId } from "../../../../../../gateway/declarations/packages/interaction/commands/src/types.js";
import type { ConversationNodeDefinition } from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
export declare const GOAL_COMMAND = "goal";
export interface GoalCommandInputData {
    readonly commandId: CommandId;
    readonly text: string;
    readonly time: number;
}
declare module "../../../../../../client-types/packages/client/ui-chat/src/client/index.js" {
    interface ChatNodeDataMap {
        'command-input': GoalCommandInputData;
    }
}
interface GoalCommandInputState extends GoalCommandInputData {
    readonly seq: number;
}
export declare function goalCommandText(event: SessionEvent<'command/run'>): string;
export declare const goalCommandInputDefinition: ConversationNodeDefinition<GoalCommandInputState>;
export {};
