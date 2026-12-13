import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-user-questions/src/client/index.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "question": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["question"];
    }
}
import type {} from "../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/packages/interaction/user-questions/src/types.js";
import type {} from "../../../../../../client-types/packages/core/tool-registry-ptc/src/types.js";
import type { ConversationNodeDefinition } from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { PropsLocale } from "../../../ui-slots/src/client/index.js";
export interface QuestionReplyQuestion {
    readonly id: string;
    readonly question: string;
    readonly header?: string;
}
export interface QuestionReplyAnswer {
    readonly id: string;
    readonly selected: readonly string[];
    readonly custom?: string;
}
export interface QuestionReplyData {
    readonly callId: string;
    readonly outcome: 'answered';
    readonly questions: readonly QuestionReplyQuestion[];
    readonly answers: readonly QuestionReplyAnswer[];
    readonly text: string;
    readonly time: number;
}
declare module "../../../../../../client-types/packages/client/ui-chat/src/client/index.js" {
    interface ChatNodeDataMap {
        'question-reply': QuestionReplyData;
    }
}
interface QuestionReplyState extends QuestionReplyData {
    readonly seq: number;
}
export declare function replyPairsOf(text: string): Pick<QuestionReplyData, 'questions' | 'answers'>;
export declare function replyAnswerValues(data: QuestionReplyData, id: string): string[];
export declare function replyClipboardText(data: QuestionReplyData, t: PropsLocale<'question'>['t']): string;
interface AnsweredQuestionState {
    readonly questions: readonly QuestionReplyQuestion[] | null;
    readonly reply: QuestionReplyState | undefined;
}
export declare const answeredQuestionDefinition: ConversationNodeDefinition<AnsweredQuestionState>;
export declare const questionReplyDefinition: ConversationNodeDefinition<QuestionReplyState>;
export {};
