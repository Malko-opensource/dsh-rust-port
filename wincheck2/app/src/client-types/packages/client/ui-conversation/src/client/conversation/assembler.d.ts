import type { SessionAssistantSettlementEntry, SessionEventLikeEntry } from "../../../../../api/session-controller/src/client/index.js";
import type { LlmAttemptId } from "../../../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { ConversationNodeDefinition, ConversationPublication, ConversationViewDefinition, ConversationViewSnapshotMap, ConversationViewSnapshotStore } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/conversation.js";
import type { ConversationGroupData, ConversationGroupDefinition, ConversationGroupedView } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/groups.js";
import type { ConversationEventRegistry } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/event-registry.js";
export declare class ConversationUpdateError extends Error {
    readonly rebuilt: boolean;
    constructor(rebuilt: boolean, options: ErrorOptions);
}
export interface ConversationEventDefinitions extends Partial<Pick<ConversationEventRegistry, 'forEvent'>> {
    entries(): readonly ConversationNodeDefinition[];
    fallbackEntry(): ConversationNodeDefinition | undefined;
}
export interface ConversationViewDefinitions {
    entries(): readonly ConversationViewDefinition[];
}
export interface ConversationGroupDefinitions {
    entries(): readonly ConversationGroupDefinition[];
    forTarget(target: string): ConversationGroupDefinition | undefined;
}
export declare class ConversationNodeAssembler implements ConversationViewSnapshotStore {
    private readonly eventDefinitions;
    private readonly viewDefinitions;
    private readonly groupDefinitions;
    private readonly contexts;
    private readonly contextsByKind;
    private readonly contextsBySeq;
    private readonly contextsByTarget;
    private readonly inputs;
    private readonly locationIndex;
    private readonly dirty;
    private readonly dirtyByTarget;
    private readonly revised;
    private readonly dependents;
    private readonly views;
    private readonly groups;
    private readonly pendingGroupStores;
    private readonly activeTargets;
    private readonly matchedDefinitions;
    private readonly matchedResults;
    private hasMore;
    private rebuildPending;
    private replacePending;
    private timelineDirty;
    constructor(eventDefinitions: ConversationEventDefinitions, viewDefinitions: ConversationViewDefinitions, groupDefinitions?: ConversationGroupDefinitions);
    openTurn(): number | undefined;
    replaceWindow(entries: readonly SessionEventLikeEntry[], hasMore: boolean): ConversationPublication;
    append(record: SessionEventLikeEntry): ConversationPublication;
    settleAssistant(attemptId: LlmAttemptId, entry?: SessionAssistantSettlementEntry): ConversationPublication;
    prepend(entries: readonly SessionEventLikeEntry[], hasMore: boolean): ConversationPublication;
    rebuildRegistry(entries?: readonly SessionEventLikeEntry[], hasMore?: boolean): ConversationPublication;
    flush(): boolean;
    private flushReplacement;
    private recoverIncremental;
    private rebuildWindow;
    private flushIncremental;
    activateTarget(target: string): boolean;
    snapshot(target: string): unknown;
    get<Target extends Extract<keyof ConversationViewSnapshotMap, string>>(target: Target): ConversationViewSnapshotMap[Target] | undefined;
    grouped<Target extends string>(target: Target): ConversationGroupedView<ConversationGroupData<Target>> | undefined;
    activityTargets(): ReadonlySet<string>;
    private sortedInputs;
    private matchInput;
    private collectInput;
    private dispatchInput;
    private createContext;
    private acceptMatch;
    private applyPendingMatches;
    private replayContexts;
    private refreshStarts;
    private replayContext;
    private indexTargetContext;
    private markDirty;
    private replaceDependencies;
    private replayRevisedDependents;
    private readerFor;
    private previousContext;
    private indexStartedContext;
    private indexStartedContexts;
    private replayDependencies;
    private refreshMatchLocations;
    private buildNode;
    private replaceView;
    private updateView;
    private publishViews;
    private buildTargetNodes;
    private buildTargetUpserts;
    private buildLocationData;
    private replaceLocationData;
    private applyDirtyLocationData;
    private resetViewBuilders;
}
