import { Service, type Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { ImageAttachmentRef } from "../../../../../../../gateway/declarations/packages/attachment/attachment/src/index.js";
import type { ISessions } from "../../../../../../../client-modules/packages/api/session-controller/src/client/contract/sessions.js";
import type { SessionBinding } from "../../../../../api/session-controller/src/client/sessions/service.js";
import type { SessionEvent, SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { ConversationViewSnapshotMap } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/conversation.js";
import type { ConversationSnapshot } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/snapshot.js";
import type { ConversationPromptSnapshot, RequestPromptInspection, SystemPromptNode } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js";
import { type SystemPromptState } from "../contract/system-prompt.js";
import { ConversationEventRegistry } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/event-registry.js";
import { ConversationViewRegistry } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/view-registry.js";
import { ConversationGroupRegistry } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/group-registry.js";
import { ConversationInteractionRegistry } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/interaction-registry.js";
import { UserTextRegistry } from "../../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/user-text-registry.js";
declare module "../../../../../api/session-controller/src/client/index.js" {
    interface SessionRetainFacetMap {
        conversation: unknown;
    }
}
export interface ConversationBinding {
    readonly snapshot: ObservableSnapshot<ConversationSnapshot>;
    readonly openTurn: ObservableSnapshot<number | undefined>;
    activate(target: string): void;
    target<Target extends Extract<keyof ConversationViewSnapshotMap, string>>(target: Target): ObservableSnapshot<ConversationViewSnapshotMap[Target] | undefined>;
}
export declare class UiConversation extends Service {
    private readonly sessions;
    readonly events: ConversationEventRegistry;
    readonly views: ConversationViewRegistry;
    readonly groups: ConversationGroupRegistry;
    readonly userText: UserTextRegistry;
    readonly interactions: ConversationInteractionRegistry;
    private readonly bindings;
    private readonly images;
    constructor(ctx: Context, sessions: ISessions);
    binding(source: SessionBinding | SessionId): ConversationBinding;
    private retainedConversation;
    imageUrl(sessionId: SessionId, attachment: ImageAttachmentRef): Promise<string>;
    peekImageUrl(sessionId: SessionId, attachment: ImageAttachmentRef): string | undefined;
    seedImageUrl(sessionId: SessionId, attachment: ImageAttachmentRef, url: string): boolean;
    inspectSystemPrompt(previous: SystemPromptState | undefined, event: SessionEvent): SystemPromptState;
    inspectRequestPrompt(previous: ConversationPromptSnapshot | undefined, event: SessionEvent<'request/header'>, system: SystemPromptNode | undefined): RequestPromptInspection;
    private drop;
}
