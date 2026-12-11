import type { ContentBlock, ToolSchema } from "../../../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { SessionEvent } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { AssistantProviderMetadataView, AssistantRequestConfig } from "./records.js";
export type { AssistantProviderMetadataView, AssistantRequestConfig, } from "./records.js";
export interface ConversationPromptSnapshot {
    config: AssistantRequestConfig;
    system: string;
    tools: readonly ToolSchema[];
    sections?: readonly EffectiveSystemSection[];
}
export interface EffectiveSystemSection {
    name: string;
    order: number;
    text: string;
}
export interface SystemSectionChange {
    name: string;
    change: 'added' | 'updated' | 'cleared' | 'reordered' | 'removed' | 'unchanged';
    text: string;
    notices: readonly string[];
}
export interface SystemMessageSections {
    changes: readonly SystemSectionChange[];
    notices: readonly string[];
    reset: boolean;
}
export interface SystemPromptNode {
    seq: number;
    time: number;
    turn: number;
    step: number;
    text: string;
    update: boolean;
    rebuilt?: true;
    sections?: readonly EffectiveSystemSection[];
    message?: SystemMessageSections;
}
export interface RequestPromptChange {
    seq: number;
    time: number;
    kind: 'initial' | 'system' | 'tools' | 'system-and-tools';
    previous?: ConversationPromptSnapshot;
    rebuilt?: true;
    message?: SystemMessageSections;
}
export interface RequestPromptInspection {
    prompt: ConversationPromptSnapshot;
    change?: RequestPromptChange;
}
export type RequestPromptInspector = (previous: ConversationPromptSnapshot | undefined, event: SessionEvent<'request/header'>, system: SystemPromptNode | undefined) => RequestPromptInspection;
export declare function inspectRequestPrompt(previous: ConversationPromptSnapshot | undefined, event: SessionEvent<'request/header'>, system: SystemPromptNode | undefined): RequestPromptInspection;
interface RequestViewBase {
    startSeq: number;
    startedAt: number;
    completedAt: number | null;
    status: 'running' | 'complete' | 'error';
    error?: string;
    errorCode?: string;
    providerMetadata?: AssistantProviderMetadataView;
    requestConfig?: AssistantRequestConfig;
    usage?: unknown;
    resultSeq?: number;
}
interface AssistantRequestView extends RequestViewBase {
    purpose: 'assistant';
    turn: number;
    step: number;
    prompt?: ConversationPromptSnapshot;
    promptChange?: RequestPromptChange;
    retry?: number;
    maxRetries?: number;
    retryDelayMs?: number;
}
interface CompactionRequestView extends RequestViewBase {
    purpose: 'compaction';
    turn: number | null;
    step: 0;
    replacementSeq?: number;
    summary?: readonly ContentBlock[];
    rawOutput?: readonly ContentBlock[];
}
export type RequestView = AssistantRequestView | CompactionRequestView;
export interface RequestInspectionSnapshot {
    requests: readonly RequestView[];
    callSchemas: ReadonlyMap<string, ToolSchema>;
}
