import type { ContextMessageNode } from "../contract/snapshot.js";
import type { ChatKey } from "../../../../../../../ported/packages/client/ui-chat/src/client/locale.ts";
export type TurnTriggerIcon = 'agent' | 'continue' | 'github' | 'goal' | 'job' | 'plugin' | 'request' | 'schedule' | 'subagent' | 'team' | 'webhook';
export declare function turnTriggerDetails(node: ContextMessageNode): {
    title: ChatKey;
    icon: TurnTriggerIcon;
    compact?: true;
};
