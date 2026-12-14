import type {} from "../../../ui-context-menu/src/client/index.js";
export type {} from "../../../../../../client-modules/packages/client/ui-conversation/src/client/user-text/session-reference-rule.js";
export interface UserTextDataMap {
    text: {
        readonly text: string;
        readonly display?: string;
    };
}
export interface UserTextFacts {
    readonly collapseWhitespace: boolean;
    readonly trimWhitespace: boolean;
}
export type { UserTextDocumentInput, UserTextEvaluator, UserTextId, UserTextNode, UserTextRule, UserTextTransformContext, } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/user-text.js";
export type { UserTextRegistry } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/user-text-registry.js";
export { apply, inject } from "./apply.js";
export { UiConversation } from "./conversation/assembly.js";
export type { ConversationBinding } from "./conversation/assembly.js";
export type { ConversationGroupRegistry } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/group-registry.js";
export type { ConversationGroupContext, ConversationGroupData, ConversationGroupDataMap, ConversationGroupDefinition, ConversationGroupedView, ConversationGroupInput, GroupKey, GroupNodePosition, GroupReference, GroupSnapshot, GroupUpdate, NodeChange, NodeKey, NodeReference, RenderEntry, } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/groups.js";
export { ConversationController, UnsupportedImageMediaTypeError } from "./service.js";
export type { IConversation } from "./service.js";
export type { ConversationContextReader, ConversationLocation, ConversationLocationData, ConversationLocationDataScope, ConversationLocationDataSource, ConversationLocationDataStore, ConversationMatch, ConversationMatchHandler, ConversationMatchResult, ConversationNodeContext, ConversationNodeDefinition, ConversationNodeDefinitionInput, ConversationPreviousContext, ConversationPublication, ConversationStartMatch, ConversationStepDataMap, ConversationTimelineSnapshot, ConversationTurnDataMap, ConversationViewBuilder, ConversationViewDefinition, ConversationViewNode, ConversationViewSnapshotMap, ConversationViewSnapshotStore, StepLocation, TurnLocation, } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/conversation.js";
export { EMPTY_CONVERSATION_SNAPSHOT, conversationPhase } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/snapshot.js";
export type { ConversationPhase, ConversationSnapshot, } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/snapshot.js";
export type { AssistantBlock, AssistantMessageNode, AssistantProviderMetadataView, AssistantRequestConfig, AssistantTiming, CommandNode, CompactionSummaryNode, ContextMessageNode, ConversationNode, ModelRetryNode, PartialAssistant, PreparingToolCall, RunningToolCall, StartedToolCall, SteeringMessageNode, TodoItem, ToolCallBlock, ToolArgs, ToolResultNode, TurnErrorNode, TurnMaxTokensNode, UnknownSurfaceNode, UserMessageNode, } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/records.js";
export type { ContextProducerView, ContextRole, KnownContextForm, } from "../../../../../../ported/packages/client/ui-conversation/src/client/contract/context-producer.ts";
export type { ConversationPromptSnapshot, EffectiveSystemSection, RequestInspectionSnapshot, RequestPromptChange, RequestPromptInspection, RequestPromptInspector, RequestView, SystemMessageSections, SystemPromptNode, SystemSectionChange, } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js";
export { inspectRequestPrompt } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js";
export type { SystemPromptState, SystemPromptInspector } from "./contract/system-prompt.js";
export type { ConversationFocus, ConversationFocusKind, ConversationFocusMap, ConversationStoreState, ConversationViewRequest, ViewTab, } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/views.js";
export { ConversationNodeAssembler } from "./conversation/assembler.js";
export type { ConversationEventDefinitions, ConversationGroupDefinitions, ConversationViewDefinitions, } from "./conversation/assembler.js";
export { ConversationDefinitionRegistry } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/definition-registry.js";
export { ConversationEventRegistry } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/event-registry.js";
export { ConversationLocationIndex } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/location-index.js";
export type { ConversationLocationDataChange } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/location-index.js";
export { ConversationViewRegistry } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/view-registry.js";
export type { ConversationKey } from "../../../../../../ported/packages/client/ui-conversation/src/client/locales.ts";
export type { ComposerAttachment, ComposerAttachmentsOwnerProps, ComposerAttachmentsProps, ComposerFileAttachment, ComposerImageAttachment, DraftFileUpload, DraftFileUploads, ComposerBarInjected, ComposerBarOwnerProps, ComposerBarProps, ComposerChainProps, ConversationHeaderActionOwnerProps, ConversationHeaderCornerOwnerProps, ConversationHeaderLineageOwnerProps, ConversationContentInputProps, ConversationContentProps, ConversationInjected, ConversationSessionHeaderInjected, ConversationSessionHeaderSlotProps, ConversationShellInjected, ConversationSessionInjected, ConversationSessionSlotProps, ConversationSlotProps, ConversationViewActionEntry, ConversationViewActionsOwnerProps, ConversationViewsProps, ConversationWidthControlsInputProps, ConversationWidthControlsProps, ConversationStore, ConvViewOwnerProps, ConvViewProps, EmptyWorkspaceOwnerProps, HeroAgentPresetOwnerProps, HeroBrandMarkOwnerProps, HeroFrameOwnerProps, InputControlOwnerProps, InputPlaceholderOwnerProps, InputZone, MessageImageLabels, MessageImageLoader, MessageImageSource, MessageImagesContentInput, MessageImagesOwnerProps, UseConversation, UserTextInput, UserTextInjected, UserTextNodeOwnerProps, UserTextNodeProps, WorkspaceSelectedHandler, WorkspaceSessionAdopter, UseConversationViews, } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/slots.js";
export type { BeginCommandRequest, CommandClaim, ConsumeTokenRequest, DraftAttachmentId, DraftInitializationOptions, DraftInitializationResult, InputActions, InputState, InsertReferenceRequest, InsertTextRequest, PickOutcome, SessionInput, SessionInputResolver, SubmitAttachment, SubmitOutcome, } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/input.js";
export type { ArbitrateKey, ArbitrateOutcome, DraftInput, DraftQuote, DraftReference, DraftSnapshot, ReferenceInsert, TokenSpan } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/draft-editor.js";
export type { ComposerBlock, ComposerBlocks } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/composer-blocks.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        conversation: import("./service.js").IConversation;
        uiConversation: import("./conversation/assembly.js").UiConversation;
    }
}
export type { TextInteractionDefinition, TextInteractionGesture, TextInteractionRequest, TextInteractionSurface, TextInteractionTrigger } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/contract/text-interaction.js";
export type { ConversationInteractionRegistry } from "../../../../../../client-modules/packages/client/ui-conversation/src/client/conversation/interaction-registry.js";
