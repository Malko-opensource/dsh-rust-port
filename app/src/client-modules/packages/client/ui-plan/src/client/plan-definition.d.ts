import type {} from "../../../../../../client-types/packages/core/tool-registry-ptc/src/types.js";
export {};
import type { ConversationNodeDefinition } from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import { type SubmittedPlan } from "./plan.js";
declare module "../../../../../../client-types/packages/client/ui-chat/src/client/index.js" {
    interface ChatNodeDataMap {
        'submitted-plan': SubmittedPlan;
    }
}
export declare const planDefinition: ConversationNodeDefinition<SubmittedPlan>;
