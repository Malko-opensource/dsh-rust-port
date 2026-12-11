/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { TurnTailOwnerProps } from "../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { ConversationNodeDefinition } from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { MarkdownFileMentions } from "../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/markdown/render.js";
import type { PresentedFile } from "../../../../../../client-types/packages/deliverables/tool-present/src/types.js";
export interface PresentedPath extends PresentedFile {
    readonly seq: number;
    readonly index: number;
}
interface ProducedPath {
    readonly path: string;
    readonly argumentPath?: string;
}
export interface ChangesTurnData {
    readonly seq: number;
}
export interface DeliverablesTurnData {
    readonly produced: readonly ProducedPath[];
    readonly presented?: readonly PresentedPath[];
    readonly changes?: ChangesTurnData;
}
declare module "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface ConversationTurnDataMap {
        deliverables: DeliverablesTurnData;
    }
}
interface DeliverablesState extends DeliverablesTurnData {
    readonly turn: number;
    readonly calls: ReadonlyMap<string, string | null>;
}
export declare function producedForClosing(data: Readonly<DeliverablesTurnData> | undefined): readonly string[];
export declare function selectProducedFiles(owner: TurnTailOwnerProps): readonly string[] | null;
export declare const deliverablesDefinition: ConversationNodeDefinition<DeliverablesState>;
export declare function changesForClosing(owner: TurnTailOwnerProps): ChangesTurnData | null;
export declare function presentedForClosing(owner: TurnTailOwnerProps): PresentedPath[];
export { basename } from "../presented.js";
export declare function producedFileMentions(paths: readonly string[], openFile: (path: string) => void, label: (path: string) => string, operations?: readonly Pick<ProducedPath, 'path' | 'argumentPath'>[], getFileTriggerProps?: (path: string) => NonNullable<ReturnType<MarkdownFileMentions['resolve']>>['contextMenuProps']): MarkdownFileMentions;
