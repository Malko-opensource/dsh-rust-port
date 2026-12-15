/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../client-types/packages/client/locale/src/client/index.js";
import type { HostObservable, InjectFace, PropsLocale, PropsRenderSlots, PropsRuntime, SessionIdOf } from "../../../../ui-slots/src/client/index.js";
import type { RemoteHostFacts } from "../../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { OpenFileOptions, PreparingToolCall, StartedToolCall, ToolResultNode, UseDisclosure } from "../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { MessageImageLoader, MessageImageSource } from "../../../../ui-conversation/src/client/contract/slots.js";
import type { AskUserQuestionAnswerItem, AskUserQuestionItem } from "../../../../../../../gateway/declarations/packages/interaction/user-questions/src/types.js";
import type { ToolFileInjected } from "../tool/file-menu.js";
declare module "../../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'tool.call.toolview': {
            kind: 'keyed';
            scope: 'session';
            owner: ToolCallOwnerProps;
        };
        'tool.call.images': {
            kind: 'single';
            scope: 'session';
            owner: ToolImagesOwnerProps;
        };
    }
}
export interface ToolImagesOwnerProps {
    images: readonly MessageImageSource[];
    loadImage: MessageImageLoader;
    align: 'start' | 'end';
}
export interface ToolCallCommonProps {
    useDisclosure: UseDisclosure;
    callId: string;
    toolName: string;
    cwd?: string | undefined;
    home?: string | undefined;
    openFile: (path: string, options?: OpenFileOptions) => void;
    loadImage: MessageImageLoader;
    inspect?: (() => void) | undefined;
}
export type ToolCallPhaseProps = {
    readonly phase: 'preparing';
    readonly block: PreparingToolCall;
} | {
    readonly phase: 'start';
    readonly block: StartedToolCall;
} | {
    readonly phase: 'result';
    readonly block: ToolResultNode;
};
export type ToolCallOwnerProps = ToolCallCommonProps & ToolCallPhaseProps;
export type ToolCallViewProps = PropsRuntime<'tool.call.toolview'>;
export type StartedToolCallViewProps = Exclude<ToolCallViewProps, {
    readonly phase: 'preparing';
}>;
export interface UserQuestionRecord {
    readonly questions: readonly AskUserQuestionItem[];
    readonly answers: readonly AskUserQuestionAnswerItem[];
}
export interface UserQuestionPanels {
    reveal(sessionId: SessionIdOf, callId: string): boolean;
    review(sessionId: SessionIdOf, callId: string, record: UserQuestionRecord): boolean;
}
declare module "../../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        userQuestionPanels: UserQuestionPanels;
    }
}
export type ToolHostInfoInjected = {
    hooks: {
        hostInfo: HostObservable<RemoteHostFacts>;
    };
};
export type ToolTreeProps = PropsRuntime<'conversation.chat.node', 'tool-call'> & PropsRenderSlots<'tool.call.toolview'> & PropsLocale<'conversation'> & InjectFace<ToolHostInfoInjected & ToolFileInjected>;
