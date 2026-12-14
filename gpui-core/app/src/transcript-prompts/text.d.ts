import type {ContentBlock} from "../gateway/declarations/packages/llm/llm/src/types.js";
export declare function extractTextContent(content: readonly ContentBlock[], options?: { separator?: string; trim?: boolean }): string;
