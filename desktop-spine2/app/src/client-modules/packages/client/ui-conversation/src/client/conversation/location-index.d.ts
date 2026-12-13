import { type AssistantLiveChunkEvent, type SessionEventLike, type SessionEventLikeEntry } from "../../../../../../../client-types/packages/api/session-controller/src/client/index.js";
import type { SessionEvent } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ConversationLocation, ConversationLocationData, ConversationTimelineSnapshot } from "../contract/conversation.js";
export interface ConversationLocationDataChange {
    readonly owner: string;
    readonly previous: ConversationLocationData | null;
    readonly next: ConversationLocationData | null;
}
export declare class ConversationLocationIndex {
    private coordinates;
    private seqsByTurn;
    private readonly stepsByTurn;
    private timeline;
    private readonly turnDataStores;
    private readonly stepDataStores;
    private readonly dirtyDataStores;
    private readonly changedTurns;
    private currentTurn;
    private currentStep;
    snapshot(): ConversationTimelineSnapshot;
    takeChangedTurns(): readonly number[];
    replaceData(entries: readonly {
        readonly owner: string;
        readonly data: ConversationLocationData;
    }[]): boolean;
    applyData(changes: readonly ConversationLocationDataChange[]): boolean;
    publishData(): void;
    locationOf(event: SessionEventLike): ConversationLocation;
    rebuild(entries: readonly SessionEventLikeEntry[]): ReadonlySet<number>;
    appendBoundary(event: SessionEvent): ReadonlySet<number>;
    appendNonBoundary(event: SessionEventLike): void;
    removeAssistantTransients(events: readonly AssistantLiveChunkEvent[]): void;
    insertAssistantSettlement(event: SessionEvent<'assistant/message'> | SessionEvent<'assistant/attempt'>): void;
    private indexTurnSeq;
    private turnData;
    private stepData;
    private mutableTurnData;
    private mutableStepData;
    private createDataStore;
    private storeFor;
    private resolve;
}
