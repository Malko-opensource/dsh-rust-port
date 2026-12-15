/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../client-types/packages/client/ui-layout/src/client/index.js";
import type {} from "../../../../../../../client-types/packages/client/ui-session/src/client/index.js";
import type { RefObject } from "../../../../../../../presentation-types.js";
import type { MessageId } from "../../../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { SessionId, SessionSeq } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { PendingSubmission } from "../../../../../../../client-types/packages/api/session-controller/src/client/index.js";
import type { FileAttachmentRef } from "../../../../../../../gateway/declarations/packages/attachment/attachment/src/index.js";
import type { InboxState } from "../../../../../../../gateway/declarations/packages/core/agent/src/types.js";
import type { CommandNode, CompactionSummaryNode, ConversationLocationDataStore, ConversationTurnDataMap, TextInteractionGesture, TextInteractionSurface, ConversationGroupData, GroupSnapshot, MessageImageLoader, MessageImageSource, MessageImagesOwnerProps, RenderEntry, TurnLocation, UserTextFacts, UserTextInput } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { HostObservable, InjectFace, KeyedSnapshotSelectorHook, PropsLocale, PropsRenderSlots, PropsRuntime, PropsRenderFactories, PropsStore, SlotHookFactory, SnapshotSelectorHook } from "../../../../ui-slots/src/client/index.js";
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { ConnectionStateSource } from "../../../../../../../gateway/declarations/packages/client/connection/src/client/index.js";
import type { FileDragActions } from "../../../../ui-primitives/src/client/file-drag-actions.js";
import type { MarkdownDelegateFenceInfo } from "../../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/markdown/MarkdownDelegate.js";
import type { MarkdownFileMentions, MarkdownLabels } from "../../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/markdown/render.js";
import type { ContextMenuTriggerProps } from "../../../../../../../client-types/packages/client/ui-context-menu/src/client/index.js";
import type { ChatKey } from "../../../../../../../ported/packages/client/ui-chat/src/client/locale.ts";
import type { createChatStore } from "../stores.js";
import type { ChatPresentationPolicy } from "../presentation-policy.js";
import type { FlowMotionRows } from "../../../../../../../client-types/packages/client/ui-chat/src/client/chat/flow-motion.js";
import type { ToolCallId } from "../../../../../../../ported/packages/client/ui-chat/src/client/contract/store.ts";
import type { ChatConversationViewNode, ChatNode, ChatNodeKind } from "./chat-nodes.js";
import type { ChatNodeProcessSource, ChatNodeSource, ChatSnapshot, ChatTurnProcessPresentation } from "./snapshot.js";
import type { TurnProcessSpec } from "./turn-process.js";
import type { PerformanceUsageMode } from "../../chat-settings.js";
export type UseChat = SnapshotSelectorHook<ChatSnapshot>;
export type UseChatNode = KeyedSnapshotSelectorHook<ChatConversationViewNode | undefined>;
export type UseChatNodeProcess = KeyedSnapshotSelectorHook<ChatTurnProcessPresentation | undefined>;
export type UsePresentation = SnapshotSelectorHook<ChatPresentationPolicy>;
export interface OpenFileOptions {
    readonly line?: number;
}
export interface TurnTailOwnerProps {
    turn: TurnLocation;
    seq: number;
    openFile: (path: string) => void;
}
export interface AssistantActionOwnerProps {
    messageId: MessageId;
}
export type QuotaNoticeCode = 'QUOTA' | 'ACCOUNT_QUOTA';
export interface QuotaNoticeState {
    code: QuotaNoticeCode;
    seq: number;
}
export interface ReasoningBodyOwnerProps {
    readonly rawText: string;
    readonly text: string;
    readonly running: boolean;
}
export interface ReasoningContentInput {
    readonly text: string;
    readonly running: boolean;
    readonly labels?: MarkdownLabels;
}
export interface QuotaNoticeOwnerProps {
    code: QuotaNoticeCode;
    message: string;
    dismiss: () => void;
    keepOpen: () => () => void;
}
export interface QuotaNoticeInjected {
    hooks: {
        notice: HostObservable<QuotaNoticeState | null>;
    };
    dismissNotice: () => void;
    keepNoticeOpen: () => () => void;
}
export type QuotaNoticeHostProps = PropsRuntime<'shell.overlay'> & PropsLocale<'chat'> & PropsRenderSlots<'shell.quota-notice'> & InjectFace<QuotaNoticeInjected>;
export interface ChatFileMentions {
    forClosing(owner: TurnTailOwnerProps, sessionId: SessionId, getFileTriggerProps?: (path: string) => ContextMenuTriggerProps): MarkdownFileMentions | undefined;
}
declare module "../../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        chatFileMentions: ChatFileMentions;
    }
}
export type UseChatNodeTurnData = <Key extends Extract<keyof ConversationTurnDataMap, string>>(key: Key) => Readonly<ConversationTurnDataMap[Key]> | undefined;
export type UseDisclosure = () => {
    readonly expanded: boolean;
    readonly setExpanded: (open: boolean) => void;
    readonly toggle: () => void;
};
export type UseGroupAction = (hidden: boolean, reveal: () => void) => RefObject<HTMLDivElement | null>;
export type UseGroupHeaderAction = (ref: RefObject<HTMLElement | null>, hidden: boolean) => void;
export interface ChatFlowHookContext {
    readonly motion: FlowMotionRows;
}
export interface ChatFlowInjected {
    hooks: {
        groupAction: SlotHookFactory<'conversation.chat.flow', UseGroupAction>;
        groupHeaderAction: SlotHookFactory<'conversation.chat.flow', UseGroupHeaderAction>;
    };
}
export interface ChatNodeHookContext {
    readonly turnData: ConversationLocationDataStore<ConversationTurnDataMap> | undefined;
    readonly disclosureReset: ObservableSnapshot<number>;
    readonly useGroupAction: UseGroupAction;
}
export interface ChatNodeInjected {
    hooks: {
        turnData: SlotHookFactory<'conversation.chat.node', UseChatNodeTurnData>;
        disclosure: SlotHookFactory<'conversation.chat.node', UseDisclosure>;
        groupAction: SlotHookFactory<'conversation.chat.node', UseGroupAction>;
    };
}
export interface UserBeforeOwnerProps {
    readonly source: unknown;
    readonly kind: 'user' | 'steering';
}
export interface ChatNodeOwnerProps {
    groupPart?: string;
    cwd?: string | undefined;
    openFile: (path: string, options?: OpenFileOptions) => void;
    inspectCall: ((callId: ToolCallId) => void) | undefined;
    inspectRequest: ((turn: number, step: number) => void) | undefined;
    forkAt: (seq: number) => void;
    loadImage: MessageImageLoader;
    turnProcess?: TurnProcessOwnerProps | undefined;
    stepRunsGrouped?: boolean | undefined;
}
export type UserContentAttachment = {
    readonly type: 'image';
    readonly image: MessageImageSource;
} | {
    readonly type: 'file';
    readonly file: FileAttachmentRef;
};
export interface UserContentData {
    readonly text: string;
    readonly attachments: readonly UserContentAttachment[];
    readonly extraBlocks: readonly unknown[];
    readonly referenceLabels?: readonly string[];
}
export interface UserContentInput extends Pick<ChatNodeOwnerProps, 'loadImage'>, Pick<UserTextInput, 'interactive' | 'ellipsis'> {
    readonly content: UserContentData;
    readonly facts: Readonly<Partial<UserTextFacts>>;
}
export interface TurnProcessOwnerProps {
    readonly hasContent: boolean;
    readonly spec: TurnProcessSpec;
    readonly foldable: boolean;
    readonly open: boolean;
    setOpen(open: boolean): void;
}
export interface PresentationInjected {
    hooks: {
        presentation: ObservableSnapshot<ChatPresentationPolicy>;
    };
}
export type ChatNodeViewProps<Kind extends ChatNodeKind = ChatNodeKind> = PropsRuntime<'conversation.chat.node', Kind> & PropsLocale<'chat'> & PropsRenderFactories;
export interface CommandRowOwnerProps {
    node: CommandNode;
    compaction?: CompactionSummaryNode;
}
export type CommandRowProps = PropsRuntime<'conversation.chat.commandview'>;
export type ChatStore = ReturnType<typeof createChatStore>;
export interface ChatScrollPosition {
    readonly anchorKey: string;
    readonly anchorTop: number;
    readonly scrollTop: number;
}
export interface PerformanceUsageInjected {
    hooks: {
        performanceUsage: ObservableSnapshot<PerformanceUsageMode>;
    };
}
export interface ChatViewInjected {
    readonly fileDrag: FileDragActions;
    resolveFilePath: (path: string) => string;
    dispatchInteraction: (gesture: TextInteractionGesture) => string | null;
    hooks: {
        interactionIds: ObservableSnapshot<readonly string[]>;
        presentation: ObservableSnapshot<ChatPresentationPolicy>;
    };
    keyedHooks: {
        chatNode: (key: string) => ChatNodeSource;
        chatNodeBottom: (key: string) => ObservableSnapshot<boolean>;
        chatNodeProcess: (key: string) => ChatNodeProcessSource;
        chatGroup: (key: string) => ObservableSnapshot<GroupSnapshot<ConversationGroupData<'chat'>> | undefined> | undefined;
    };
    openExternalLink: (url: string) => void;
    openFile: (path: string, options?: OpenFileOptions) => Promise<void>;
    loadOlder: () => void;
    consumeOlder: () => boolean;
    loadThrough: (seq: SessionSeq) => Promise<void>;
    loadImage: MessageImageLoader;
    chatScroll: {
        save: (position: ChatScrollPosition | null) => void;
        read: () => ChatScrollPosition | null;
    };
    forkAt: (seq: number) => void;
}
export type ChatFlowDataInjected = Pick<ChatViewInjected, 'keyedHooks'> & {
    hooks: Pick<ChatViewInjected['hooks'], 'presentation'> & {
        connectionState: ConnectionStateSource;
    };
};
export interface ChatFlowOwnerProps extends Pick<ChatNodeOwnerProps, 'cwd' | 'openFile' | 'inspectCall' | 'inspectRequest' | 'forkAt' | 'loadImage'> {
    readonly entries: readonly RenderEntry[];
    readonly pendingInputs: readonly (PendingSubmission | InboxState['next-step'][number])[];
    readonly lastInputTurn: number | undefined;
    readonly deferCollapse: boolean;
}
export type ChatFlowSlotProps = PropsRuntime<'conversation.chat.flow'> & PropsRenderSlots<'conversation.chat.node'> & PropsRenderFactories & PropsStore<ChatStore> & InjectFace<ChatFlowDataInjected> & PropsLocale<'chat'>;
export type ChatViewSlotProps = PropsRuntime<'conversation.view'> & PropsRenderSlots<'conversation.chat.flow' | 'conversation.chat.text-interaction' | 'conversation.chat.markdown.fence' | 'conversation.chat.aside'> & PropsStore<ChatStore> & InjectFace<ChatViewInjected> & PropsLocale<'chat'>;
export type MessageImagesProps = PropsRuntime<'conversation.chat.user.images' | 'conversation.chat.message.images'> & PropsRenderFactories;
declare module "../../../../ui-slots/src/client/index.js" {
    interface SessionStandardProps {
        useChat: UseChat;
    }
    interface LocaleNamespaceMap {
        chat: ChatKey;
    }
    interface SlotFactoryMap {
        'conversation.chat.user.content': {
            scope: 'session';
            props: UserContentInput;
            locale: 'chat';
            children: {
                'conversation.chat.user.images': {
                    kind: 'single';
                    scope: 'session';
                };
            };
        };
        'conversation.chat.reasoning.content': {
            scope: 'root';
            props: ReasoningContentInput;
            locale: 'chat';
        };
    }
    interface SlotMap {
        'conversation.chat.text-interaction': {
            kind: 'keyed';
            scope: 'session';
            owner: TextInteractionSurface;
        };
        'conversation.chat.markdown.fence': {
            kind: 'hoc';
            scope: 'session';
            owner: MarkdownDelegateFenceInfo;
        };
        'conversation.chat.aside': {
            kind: 'single';
            scope: 'session';
        };
        'conversation.chat.flow': {
            kind: 'single';
            scope: 'session';
            owner: ChatFlowOwnerProps;
            hookContext: ChatFlowHookContext;
            inject: ChatFlowInjected;
        };
        'conversation.chat.node': {
            kind: 'keyed';
            scope: 'session';
            owner: ChatNodeOwnerProps;
            keyProps: {
                [Kind in ChatNodeKind]: {
                    node: ChatNode<Kind>;
                };
            };
            hookContext: ChatNodeHookContext;
            inject: ChatNodeInjected;
        };
        'conversation.chat.user.before': {
            kind: 'chain';
            scope: 'session';
            owner: UserBeforeOwnerProps;
        };
        'conversation.chat.message.images': {
            kind: 'single';
            scope: 'session';
            owner: MessageImagesOwnerProps;
        };
        'conversation.chat.user.images': {
            kind: 'single';
            scope: 'session';
            owner: MessageImagesOwnerProps;
        };
        'conversation.chat.commandview': {
            kind: 'keyed';
            scope: 'session';
            owner: CommandRowOwnerProps;
        };
        'conversation.chat.reasoning.body': {
            kind: 'single';
            scope: 'session';
            owner: ReasoningBodyOwnerProps;
        };
        'conversation.chat.turnTail': {
            kind: 'list';
            scope: 'session';
            owner: TurnTailOwnerProps;
        };
        'conversation.chat.assistant-actions': {
            kind: 'list';
            scope: 'session';
            owner: AssistantActionOwnerProps;
        };
        'shell.quota-notice': {
            kind: 'chain';
            scope: 'root';
            owner: QuotaNoticeOwnerProps;
        };
    }
}
