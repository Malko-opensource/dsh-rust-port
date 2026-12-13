import type { ConversationGroupDefinition, ConversationGroupInput, GroupUpdate } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { ChatConversationViewNode } from "../contract/chat-nodes.js";
import type { ProcessGroupData } from "../contract/process-groups.js";
type ProcessInput = ConversationGroupInput<ChatConversationViewNode>;
/** Session-local Turn results; ordinary updates never read other Turns' Node contents. */
export declare class ProcessState {
    private turns;
    private order;
    private pending;
    /**
     * Consume one synchronous Builder input without retaining its readers.
     * @param input - projected Node changes, indexed positions, and Turn lifecycle.
     */
    accept(input: ProcessInput): void;
    private rootEntries;
    /**
     * Read pending output without advancing State.
     * @returns the repeatable update for the last input batch.
     */
    output(): GroupUpdate<ProcessGroupData> | null;
}
/** Chat's registered business grouping; presentation modes never enter its State. */
export declare const processGroupDefinition: ConversationGroupDefinition<ChatConversationViewNode, ProcessState, ProcessGroupData> & {
    readonly target: 'chat';
};
export {};
