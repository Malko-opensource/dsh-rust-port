/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type {} from "../../../../../../../client-types/packages/client/ui-layout/src/client/index.js";
import type { ReactNode, RefObject } from "../../../../../../../presentation-types.js";
import type { FileAttachmentRef, ImageAttachmentRef } from "../../../../../../../gateway/declarations/packages/attachment/attachment/src/index.js";
import type { SessionSnapshot } from "../../../../../../../client-types/packages/api/session-controller/src/client/index.js";
import type { FileUploadReceiptId } from "../../../../../../../client-types/packages/client/file-upload/src/client/index.js";
import type { FileDragActions } from "../../../../ui-primitives/src/client/file-drag-actions.js";
import type { ImageLightboxLabels } from "../../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/ImageLightbox.js";
import type { WorkspaceSnapshot } from "../../../../../../../client-types/packages/api/workspace-controller/src/client/index.js";
import type { MaybeSnapshotSelectorHook, ObservableSnapshot, SnapshotSelectorHook } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { ChildrenDecl, FactoryComponentPropsOf, FactoryLocalComponentPropsOf, InjectFace, PropsLocale, PropsRenderFactories, PropsRenderSlots, PropsRuntime, PropsStore } from "../../../../ui-slots/src/client/index.js";
import type { SessionPendingInteraction } from "../../../../../../../client-types/packages/client/ui-session/src/client/index.js";
import type { SessionId, SessionSeq } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { WorkspaceId } from "../../../../../../../gateway/declarations/packages/workspace/workspace/src/types.js";
import type { ComposerBlock } from "./composer-blocks.js";
import type { DraftAttachmentId, InputActions, InputNotice, InputState } from "./input.js";
import type { ComposerKeyboard, DraftSnapshot, EditSelection } from "./draft-editor.js";
import type { createConversationStore } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/stores.js";
import type { BusyEnterBehavior } from "../../submission-settings.js";
import type { ConversationSnapshot } from "./snapshot.js";
import type { ConversationFocus, ConversationViewRequest, ViewTab } from "./views.js";
import type { UserTextDocumentInput, UserTextEvaluator, UserTextId, UserTextNode } from "./user-text.js";
declare module "../../../../../../../client-types/packages/client/ui-context-menu/src/client/index.js" {
    interface ContextMenuTargetMap {
        sessionHeader: {
            readonly sessionId: SessionId;
        };
    }
}
export type ComposerAttachment = ComposerImageAttachment | ComposerFileAttachment;
export interface ComposerImageAttachment {
    kind: 'image';
    id: DraftAttachmentId;
    file: File;
    previewUrl: string;
    width?: number;
    height?: number;
}
export interface ComposerFileAttachment {
    kind: 'file';
    id: DraftAttachmentId;
    file: File;
}
export type DraftFileUpload = {
    readonly status: 'uploading';
    readonly loaded: number;
    readonly total?: number;
} | {
    readonly status: 'ready';
    readonly receiptId: FileUploadReceiptId;
    readonly file: FileAttachmentRef;
} | {
    readonly status: 'ready';
    readonly receiptId: FileUploadReceiptId;
} | {
    readonly status: 'error';
    readonly message: string;
    readonly reason?: string;
};
export type DraftFileUploads = Readonly<Record<string, DraftFileUpload>>;
export interface ComposerAttachmentsOwnerProps {
    attachments: readonly ComposerAttachment[];
    canAcceptDrop: boolean;
    onAddFiles: (files: readonly File[], directories?: ReadonlySet<File>) => void;
    onRemoveAttachment: (id: DraftAttachmentId) => void;
    uploads: DraftFileUploads;
    onRetryFile: (id: DraftAttachmentId) => void;
    uploadFailureText: (reason: string) => string;
    dropLimits?: {
        readonly count: number;
        readonly size: string;
    } | undefined;
}
export type MessageImageSource = {
    readonly attachment: ImageAttachmentRef;
    readonly label?: string;
} | {
    readonly preview: {
        readonly url: string;
        readonly name?: string;
        readonly width?: number;
        readonly height?: number;
    };
};
export type MessageImageLoader = ((attachment: ImageAttachmentRef) => Promise<string>) & {
    peek?: (attachment: ImageAttachmentRef) => string | undefined;
};
export interface MessageImagesOwnerProps {
    images: readonly MessageImageSource[];
    loadImage: MessageImageLoader;
    align: 'start' | 'end';
    compact?: boolean;
    thumbnail?: boolean;
}
export interface MessageImageLabels {
    image: string;
    open: string;
    openNamed: (label: string) => string;
    loading: string;
    loadFailed: string;
    lightbox: ImageLightboxLabels;
}
export interface MessageImagesContentInput extends MessageImagesOwnerProps {
    readonly labels?: MessageImageLabels;
}
export interface UserTextInput extends UserTextDocumentInput {
    readonly interactive?: boolean;
    readonly ellipsis?: boolean;
}
export interface UserTextInjected {
    hooks: {
        userTextRevision: ObservableSnapshot<number>;
    };
    createUserTextEvaluator: () => UserTextEvaluator;
    reportTransformFailure: (error: unknown) => void;
}
export interface UserTextNodeOwnerProps {
    readonly raw: string;
    readonly interactive: boolean;
}
export type UserTextNodeProps<Id extends UserTextId = UserTextId> = PropsRuntime<'conversation.user.text.node', Id>;
export type UseConversation = SnapshotSelectorHook<ConversationSnapshot>;
export type UseConversationViews = SnapshotSelectorHook<readonly ViewTab[]>;
declare module "../../../../ui-slots/src/client/index.js" {
    interface SlotFactoryMap {
        'conversation.user.text': {
            scope: 'session';
            props: UserTextInput;
            inject: UserTextInjected;
            children: {
                'conversation.user.text.node': {
                    kind: 'keyed';
                    scope: 'session';
                    inline: true;
                };
            };
        };
        'conversation.images.content': {
            scope: 'root';
            props: MessageImagesContentInput;
            inject: {
                readonly fileDrag: FileDragActions;
            };
            locale: 'conversation';
        };
    }
    interface SlotMap {
        'conversation.user.text.node': {
            kind: 'keyed';
            scope: 'session';
            inline: true;
            owner: UserTextNodeOwnerProps;
            keyProps: {
                [Id in UserTextId]: {
                    node: UserTextNode<Id>;
                };
            };
        };
        'main.conversation': {
            kind: 'single';
            scope: 'session-maybe';
            inject: ConversationShellInjected;
        };
        'conversation.session': {
            kind: 'single';
            scope: 'session';
            owner: {
                view?: string;
            };
        };
        'conversation.header': {
            kind: 'single';
            scope: 'session-maybe';
        };
        'conversation.session.header': {
            kind: 'single';
            scope: 'session';
            owner: {
                hideChrome: boolean;
            };
        };
        'conversation.session.header.lineage': {
            kind: 'single';
            scope: 'session';
            owner: ConversationHeaderLineageOwnerProps;
        };
        'conversation.session.header.actions': {
            kind: 'list';
            scope: 'session';
            owner: ConversationHeaderActionOwnerProps;
        };
        'conversation.session.header.utilities': {
            kind: 'list';
            scope: 'session';
            owner: ConversationHeaderActionOwnerProps;
        };
        'conversation.header.leading': {
            kind: 'single';
            scope: 'root';
            owner: ConversationHeaderLeadingOwnerProps;
        };
        'conversation.session.header.corner': {
            kind: 'single';
            scope: 'session';
            owner: ConversationHeaderCornerOwnerProps;
        };
        'conversation.session.header.views.actions': {
            kind: 'list';
            scope: 'root';
            owner: ConversationViewActionsOwnerProps;
        };
        'conversation.view': {
            kind: 'list';
            scope: 'session';
            owner: ConvViewOwnerProps;
        };
        'conversation.composer': {
            kind: 'chain';
            scope: 'session';
            owner: ComposerChainProps;
        };
        'conversation.hero.workspace': {
            kind: 'single';
            scope: 'root';
            owner: EmptyWorkspaceOwnerProps;
        };
        'conversation.hero.frame': {
            kind: 'hoc';
            scope: 'root';
            owner: HeroFrameOwnerProps;
        };
        'conversation.hero.brand.mark': {
            kind: 'single';
            scope: 'root';
            owner: HeroBrandMarkOwnerProps;
        };
        'conversation.hero.agentPreset': {
            kind: 'single';
            scope: 'session-maybe';
            owner: HeroAgentPresetOwnerProps;
        };
        'conversation.hero.options': {
            kind: 'list';
            scope: 'session';
        };
        'conversation.input.dock': {
            kind: 'list';
            scope: 'session';
            owner: InputZone;
        };
        'conversation.input.overlay': {
            kind: 'list';
            scope: 'session';
        };
        'conversation.composer.dock': {
            kind: 'list';
            scope: 'session';
        };
        'conversation.input.left': {
            kind: 'list';
            scope: 'session';
        };
        'conversation.input.right': {
            kind: 'list';
            scope: 'session';
        };
        'conversation.input.activity': {
            kind: 'single';
            scope: 'session';
            owner: InputActivityOwnerProps;
        };
        'conversation.composer.bar': {
            kind: 'single';
            scope: 'session-maybe';
            owner: ComposerBarOwnerProps;
        };
        'conversation.input.placeholder': {
            kind: 'chain';
            scope: 'session';
            inline: true;
            owner: InputPlaceholderOwnerProps;
        };
        'conversation.input.attachments': {
            kind: 'single';
            scope: 'session-maybe';
            owner: ComposerAttachmentsOwnerProps;
        };
        'conversation.input.plan': {
            kind: 'single';
            scope: 'session';
            owner: InputControlOwnerProps;
        };
        'conversation.input.permission': {
            kind: 'single';
            scope: 'session';
            owner: InputControlOwnerProps;
        };
        'conversation.input.model': {
            kind: 'single';
            scope: 'session';
            owner: InputControlOwnerProps;
        };
    }
    interface SlotFactoryMap {
        'conversation.content': {
            scope: 'session-maybe';
            props: ConversationContentInputProps;
            children: {
                'conversation.session': {
                    kind: 'single';
                    scope: 'session';
                };
                'conversation.composer': {
                    kind: 'chain';
                    scope: 'session';
                };
                'conversation.composer.bar': {
                    kind: 'single';
                    scope: 'session-maybe';
                };
                'conversation.input.dock': {
                    kind: 'list';
                    scope: 'session';
                };
                'conversation.hero.frame': {
                    kind: 'hoc';
                    scope: 'root';
                };
                'conversation.hero.brand.mark': {
                    kind: 'single';
                    scope: 'root';
                };
                'conversation.hero.workspace': {
                    kind: 'single';
                    scope: 'root';
                };
                'conversation.hero.agentPreset': {
                    kind: 'single';
                    scope: 'session-maybe';
                };
                'conversation.hero.options': {
                    kind: 'list';
                    scope: 'session';
                };
            };
            inject: ConversationInjected;
            locale: 'conversation';
            slots: {
                views: {
                    scope: 'session';
                };
                widthControls: {
                    scope: 'root';
                    props: ConversationWidthControlsInputProps;
                };
            };
        };
    }
    interface GlobalStandardProps {
        useWorkspaces: SnapshotSelectorHook<WorkspaceSnapshot>;
    }
    interface SessionStandardProps {
        useConversation: UseConversation;
        useInput: SnapshotSelectorHook<InputState>;
        inputActions: InputActions;
    }
    interface SessionMaybeStandardProps {
        useConversation: MaybeSnapshotSelectorHook<ConversationSnapshot>;
        useInput: MaybeSnapshotSelectorHook<InputState>;
        inputActions: InputActions | undefined;
    }
}
export interface HeroAgentPresetOwnerProps {
    children?: never;
}
export interface ConversationHeaderActionOwnerProps {
    children?: never;
}
export interface ConversationHeaderCornerOwnerProps {
    children?: never;
}
export interface ConversationHeaderLeadingOwnerProps {
    children?: never;
}
export interface ConversationHeaderLineageOwnerProps {
    lineageSessionId: SessionId;
    displayTitle: string;
    openTitle?: () => void;
}
export interface InputZone {
    readonly session: SessionSnapshot;
    readonly input: InputState;
}
export interface ConvViewOwnerProps {
    inspectCall: ((callId: string) => void) | undefined;
    inspectRequest: ((turn: number, step: number) => void) | undefined;
    viewRequest: ConversationViewRequest | null;
    openView: (view: string, focus: ConversationFocus) => void;
    completeViewRequest: () => void;
}
export type ConvViewProps = PropsRuntime<'conversation.view'>;
export type WorkspaceSessionAdopter = (sessionId: SessionId) => void;
export type WorkspaceSelectedHandler = (workspaceId: WorkspaceId, adopt: WorkspaceSessionAdopter) => Promise<void>;
export interface ConversationShellInjected {
    openWorkspace: WorkspaceSelectedHandler;
}
export interface ConversationInjected {
    moveDraft: WorkspaceSessionAdopter;
    hooks: {
        composerBlock: ObservableSnapshot<ComposerBlock | undefined>;
    };
}
export interface ConversationSessionInjected {
    readonly hooks: {
        readonly conversationViews: ObservableSnapshot<readonly ViewTab[]>;
        readonly inspectCall: ObservableSnapshot<ConvViewOwnerProps['inspectCall']>;
        readonly inspectRequest: ObservableSnapshot<ConvViewOwnerProps['inspectRequest']>;
    };
    bindDraftPersistence: (write: (draft: DraftSnapshot) => void) => () => void;
    openView: (view: string, focus: ConversationFocus) => void;
}
export interface ConversationViewActionEntry {
    readonly id: string;
    readonly label: string;
    readonly pinned: boolean;
    readonly active?: boolean;
}
export interface ConversationViewActionsOwnerProps {
    readonly entries: readonly ConversationViewActionEntry[];
    readonly onOpen: (id: string) => void;
    readonly onPinnedChange: (id: string, pinned: boolean) => void;
    readonly onDismiss: () => void;
}
export interface ConversationSessionHeaderInjected {
    readonly hooks: {
        readonly conversationViews: ObservableSnapshot<readonly ViewTab[]>;
        readonly entryPins: ObservableSnapshot<readonly string[]>;
        readonly entryActions: ObservableSnapshot<boolean>;
    };
    setPinned: (id: string, pinned: boolean) => void;
    open: (sessionId: SessionId) => void;
    selectView: (view: string) => void;
}
export interface ComposerBarOwnerProps {
    variant: 'hero' | 'composer';
    occurrence: ConversationContentInputProps['variant'];
    blocked?: {
        readonly reason: string;
    };
    disabled?: boolean;
    workspacePickerOpen?: boolean;
    onRequestWorkspace?: () => void;
    placeholder?: string;
    accessory?: ReactNode;
}
export interface ComposerFileIntakeTarget {
    readonly card: HTMLElement;
    readonly occurrence: ConversationContentInputProps['variant'];
    readonly accepts: () => boolean;
    readonly add: (files: readonly File[], directories?: ReadonlySet<File>) => void;
}
export type ComposerFileIntake = (target: ComposerFileIntakeTarget) => () => void;
export interface ComposerBarInjected {
    registerFileIntake: ComposerFileIntake;
    keyboard: ComposerKeyboard | undefined;
    addFiles: ((files: readonly File[], directories?: ReadonlySet<File>) => string | null) | undefined;
    removeAttachment: ((id: DraftAttachmentId) => void) | undefined;
    resolveDraftAttachments: ((ids: readonly DraftAttachmentId[]) => readonly ComposerAttachment[]) | undefined;
    retryFileUpload: ((id: DraftAttachmentId) => void) | undefined;
    toggleCommandMenu: ((selection: EditSelection) => void) | undefined;
    stop: (() => void) | undefined;
    retry: ((failureSeq: SessionSeq) => void) | undefined;
    hooks: {
        stopShortcut: ObservableSnapshot<readonly string[]>;
        busyEnter: ObservableSnapshot<BusyEnterBehavior>;
        fileUploads: ObservableSnapshot<DraftFileUploads>;
        notices: ObservableSnapshot<InputNotice | null>;
        lexicon: ObservableSnapshot<ReadonlyMap<'/' | '@', readonly string[]>>;
        menuLauncher: ObservableSnapshot<string | null>;
    };
}
export interface InputControlOwnerProps {
    locked: boolean;
}
export interface InputActivityOwnerProps extends InputControlOwnerProps {
    onActiveChange: (active: boolean) => void;
}
declare const baseComposerChildren: {
    readonly 'conversation.input.attachments': {
        readonly kind: "single";
        readonly scope: "session-maybe";
    };
    readonly 'conversation.input.overlay': {
        readonly kind: "list";
        readonly scope: "session";
    };
    readonly 'conversation.input.permission': {
        readonly kind: "single";
        readonly scope: "session";
    };
    readonly 'conversation.input.left': {
        readonly kind: "list";
        readonly scope: "session";
    };
    readonly 'conversation.input.plan': {
        readonly kind: "single";
        readonly scope: "session";
    };
    readonly 'conversation.input.right': {
        readonly kind: "list";
        readonly scope: "session";
    };
    readonly 'conversation.input.model': {
        readonly kind: "single";
        readonly scope: "session";
    };
    readonly 'conversation.input.activity': {
        readonly kind: "single";
        readonly scope: "session";
    };
    readonly 'conversation.composer.dock': {
        readonly kind: "list";
        readonly scope: "session";
    };
};
export declare const inputBarChildren: {
    readonly 'conversation.input.placeholder': {
        readonly kind: "chain";
        readonly scope: "session";
        readonly inline: true;
    };
    readonly 'conversation.input.attachments': {
        readonly kind: "single";
        readonly scope: "session-maybe";
    };
    readonly 'conversation.input.overlay': {
        readonly kind: "list";
        readonly scope: "session";
    };
    readonly 'conversation.input.permission': {
        readonly kind: "single";
        readonly scope: "session";
    };
    readonly 'conversation.input.left': {
        readonly kind: "list";
        readonly scope: "session";
    };
    readonly 'conversation.input.plan': {
        readonly kind: "single";
        readonly scope: "session";
    };
    readonly 'conversation.input.right': {
        readonly kind: "list";
        readonly scope: "session";
    };
    readonly 'conversation.input.model': {
        readonly kind: "single";
        readonly scope: "session";
    };
    readonly 'conversation.input.activity': {
        readonly kind: "single";
        readonly scope: "session";
    };
    readonly 'conversation.composer.dock': {
        readonly kind: "list";
        readonly scope: "session";
    };
};
export type ComposerBarProps<K extends keyof ChildrenDecl = keyof typeof baseComposerChildren> = PropsRuntime<'conversation.composer.bar'> & PropsRenderSlots<K> & InjectFace<ComposerBarInjected> & PropsLocale<'conversation'>;
export interface InputPlaceholderOwnerProps {
    readonly sessionId: SessionId;
}
export interface ComposerChainProps {
    sessionId: SessionId | undefined;
    session: SessionSnapshot | undefined;
    pendingInteraction: SessionPendingInteraction | undefined;
}
export interface HeroFrameOwnerProps {
    hero: boolean;
}
export interface HeroBrandMarkOwnerProps {
    size: number;
}
export type ConversationSlotProps = PropsRuntime<'main.conversation'> & PropsRenderSlots<'conversation.header'> & PropsRenderFactories;
export interface ConversationContentInputProps {
    variant: 'main' | 'embedded';
    phase: 'settling' | 'hero' | 'active';
    hero: boolean;
    onWorkspaceSelected: WorkspaceSelectedHandler;
    headline?: string | undefined;
}
export interface ConversationWidthControlsInputProps {
    container: HTMLDivElement | null;
    phase: ConversationContentInputProps['phase'];
}
export type ConversationContentProps = FactoryComponentPropsOf<'conversation.content'>;
export type ConversationStore = ReturnType<typeof createConversationStore>;
export type ConversationViewsProps = FactoryLocalComponentPropsOf<'conversation.content', 'views'>;
export type ConversationWidthControlsProps = FactoryLocalComponentPropsOf<'conversation.content', 'widthControls'>;
export type ConversationSessionSlotProps = PropsRuntime<'conversation.session'> & PropsRenderSlots<'conversation.view'> & PropsStore<ConversationStore> & InjectFace<ConversationSessionInjected>;
export type ConversationHeaderProps = PropsRuntime<'conversation.header'> & PropsRenderSlots<'conversation.header.leading' | 'conversation.session.header'>;
export type ConversationSessionHeaderSlotProps = PropsRuntime<'conversation.session.header'> & PropsRenderFactories & PropsRenderSlots<'conversation.session.header.lineage' | 'conversation.session.header.actions' | 'conversation.session.header.utilities' | 'conversation.session.header.corner' | 'conversation.session.header.views.actions'> & PropsStore<ConversationStore> & InjectFace<ConversationSessionHeaderInjected> & PropsLocale<'conversation'>;
export type ComposerAttachmentsProps = PropsRuntime<'conversation.input.attachments'> & PropsLocale<'conversation'>;
export interface EmptyWorkspaceOwnerProps {
    open: boolean;
    anchorRef?: RefObject<HTMLElement | null>;
    selectedId?: WorkspaceId | undefined;
    onPick: (workspaceId: WorkspaceId) => void;
    onClose: () => void;
}
export {};
