/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { ConversationBinding } from "../../../../../../../../client-types/packages/client/ui-conversation/src/client/conversation/assembly.js";
import type { ObservableSnapshot } from "../../../../../../../../ported/packages/client/store/src/client/contract.ts";
import { type InspectorRecord, type InspectorRow } from "../../../../../../../../ported/packages/experimental/session-inspector/src/client/views/table-model.ts";
import type { SessionId } from "../../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { InspectorObjects } from "../objects.js";
import { type InspectorPickTarget } from "./pick-match.js";
export declare class ChatNodeModel implements ObservableSnapshot<readonly InspectorRow[]> {
    private readonly binding;
    private readonly rows;
    private readonly sources;
    private readonly groups;
    private entries;
    private order;
    private keys;
    private anchors;
    private nodeStore;
    private grouped;
    private subscribers;
    private disconnect;
    private queued;
    private readonly targets;
    private readonly objectIndex;
    constructor(binding: ConversationBinding);
    objects(sessionId: SessionId): InspectorObjects;
    getSnapshot: () => readonly InspectorRow[];
    pick(target: InspectorPickTarget): string | undefined;
    subscribe: (listener: () => void) => (() => void);
    row: (key: string) => ObservableSnapshot<InspectorRecord | undefined> | undefined;
    private refresh;
    private schedule;
}
