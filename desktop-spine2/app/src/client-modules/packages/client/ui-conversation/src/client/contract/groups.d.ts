import type { Branded } from "../../../../../../../client-types/packages/util/brand/src/index.js";
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { ConversationTimelineSnapshot, ConversationViewNode } from "./conversation.js";
export type NodeKey = Branded<'ConversationNodeKey'>;
export type GroupKey = Branded<'ConversationGroupKey'>;
export interface NodeReference {
    readonly kind: 'node';
    readonly key: NodeKey;
    readonly groupPart?: string;
}
export interface GroupReference {
    readonly kind: 'group';
    readonly key: GroupKey;
}
export type RenderEntry = NodeReference | GroupReference;
export interface GroupSnapshot<Data> {
    readonly key: GroupKey;
    readonly data: Data;
    readonly members: readonly NodeReference[];
}
export interface GroupUpdate<Data> {
    readonly entries?: readonly RenderEntry[];
    readonly groups: {
        readonly kind: 'replace';
        readonly snapshots: readonly GroupSnapshot<Data>[];
    } | {
        readonly kind: 'apply';
        readonly upserts: readonly GroupSnapshot<Data>[];
        readonly removes: readonly GroupKey[];
    };
}
export interface NodeChange<Node> {
    readonly previous: Node | undefined;
    readonly current: Node;
}
export interface GroupNodePosition {
    readonly turn: number | undefined;
    readonly previous: NodeKey | undefined;
    readonly next: NodeKey | undefined;
}
interface GroupInputNodes<Node> {
    readonly order: readonly NodeKey[];
    readonly readNode: (key: NodeKey) => Node | undefined;
    readonly readTurn: (turn: number) => readonly NodeKey[];
    readonly readPosition: (key: NodeKey) => GroupNodePosition | undefined;
    readonly timeline: ConversationTimelineSnapshot;
}
export type ConversationGroupInput<Node> = GroupInputNodes<Node> & ({
    readonly kind: 'replace';
} | {
    readonly kind: 'apply';
    readonly changes: readonly NodeChange<Node>[];
    readonly changedTurns: readonly number[];
    readonly changedTurnOrders: readonly number[];
});
export interface ConversationGroupContext<State> {
    readonly state: State;
}
export interface ConversationGroupDefinition<Node extends ConversationViewNode = ConversationViewNode, State = unknown, Data = unknown> {
    readonly kind: string;
    readonly target: string;
    create(): State;
    update(context: ConversationGroupContext<State>, input: ConversationGroupInput<Node>): State;
    buildGroups(context: ConversationGroupContext<State>): GroupUpdate<Data> | null;
}
export interface ConversationGroupDataMap {
}
export type ConversationGroupData<Target extends string> = Target extends keyof ConversationGroupDataMap ? ConversationGroupDataMap[Target] : never;
export interface ConversationGroupedView<Data> {
    readonly entries: readonly RenderEntry[];
    groupSource(key: GroupKey): ObservableSnapshot<GroupSnapshot<Data> | undefined>;
}
export {};
