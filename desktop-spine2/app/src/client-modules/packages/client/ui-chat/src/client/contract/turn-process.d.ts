import type { ChatNode } from "./chat-nodes.js";
export interface TurnProcessSpec {
    readonly turn: number;
    readonly controlAnchorSeq: number;
    readonly processStartSeq: number;
    readonly answerAnchorSeq: number | null;
    readonly answerStep: number | null;
    readonly inlineReasoning: boolean;
    readonly messageCount: number;
    readonly toolCallCount: number;
    readonly subagentCount: number;
}
export declare function sameTurnProcessSpec(left: TurnProcessSpec, right: TurnProcessSpec): boolean;
export declare function isSubagentDelegationTool(name: string): boolean;
export declare function turnProcessAlwaysOpen(node: ChatNode | undefined): boolean;
