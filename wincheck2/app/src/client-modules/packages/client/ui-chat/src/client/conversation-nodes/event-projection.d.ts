import type { ContentBlock, StreamChunk } from "../../../../../../../gateway/declarations/packages/llm/llm/src/types.js";
import type { AssistantBlock, ContextProducerView, KnownContextForm } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
export declare function contextForm(source: unknown): KnownContextForm | null;
export declare function contextProducer(source: unknown): ContextProducerView;
export declare function sessionRecallLabels(source: unknown): string[];
export declare function skillInvocationName(source: unknown): string | null;
export declare function toAssistantBlocks(content: readonly ContentBlock[]): AssistantBlock[];
export declare function toAssistantBlock(block: ContentBlock): AssistantBlock;
export declare function emptyAssistantBlock(blockType: string): AssistantBlock;
export interface DisplayFailure {
    readonly code?: string;
    readonly message: string;
}
export declare function displayFailure(failure: unknown): DisplayFailure;
export declare function isTokenDelta(chunk: StreamChunk): boolean;
