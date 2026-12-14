/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { TerminalBlockLabels, TerminalBlockProps } from "../../../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/TerminalBlock.js";
import type { TranslateNS } from "../../../../../ui-slots/src/client/index.js";
import type { ToolCallBlock } from "../../../../../ui-conversation/src/client/contract/records.js";
export declare function terminalBlockLabels(t: TranslateNS<'conversation'>): TerminalBlockLabels;
export interface TerminalCardModel {
    card: Pick<TerminalBlockProps, 'cwd' | 'output' | 'exitCode' | 'signal' | 'running' | 'background'>;
    copy: {
        readonly kind: 'shell';
        readonly command: string;
        readonly description: string | undefined;
    } | {
        readonly kind: 'terminal-send';
        readonly text: string;
        readonly sessionId: string;
    };
}
interface LocalizedTerminalCardModel {
    readonly card: Pick<TerminalBlockProps, 'command' | 'cwd' | 'output' | 'exitCode' | 'signal' | 'running' | 'background'>;
    readonly description: string | undefined;
}
export declare function localizeTerminalCardModel(model: TerminalCardModel, t: TranslateNS<'conversation'>): LocalizedTerminalCardModel;
export declare function terminalFailed(model: TerminalCardModel): boolean;
export declare function terminalExitLabel(model: TerminalCardModel | null | undefined, t: TranslateNS<'conversation'>): string | null;
export declare function isBackgroundShellCall(block: ToolCallBlock): boolean;
export declare function isSettledPersistentShellCall(block: ToolCallBlock): boolean;
export declare function isSpilledShellCall(block: ToolCallBlock): boolean;
export declare function terminalCardModel(block: ToolCallBlock, sessionCwd?: string): TerminalCardModel | null;
export {};
