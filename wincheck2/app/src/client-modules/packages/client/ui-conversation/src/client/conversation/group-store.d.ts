import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { ConversationViewNode } from "../contract/conversation.js";
import type { ConversationGroupedView, GroupKey, GroupSnapshot, GroupUpdate, NodeKey, RenderEntry } from "../contract/groups.js";
export declare class ConversationGroupStore<Data> implements ConversationGroupedView<Data> {
    private root;
    private rootGroups;
    private readonly groups;
    private readonly placements;
    private readonly sources;
    private readonly dirty;
    get entries(): readonly RenderEntry[];
    groupSource(key: GroupKey): ObservableSnapshot<GroupSnapshot<Data> | undefined>;
    prepareAndInstall(update: GroupUpdate<Data>, readNode: (key: NodeKey) => ConversationViewNode | undefined): void;
    publish(): void;
    clear(): void;
    private collectRootGroups;
    private collectChanges;
}
