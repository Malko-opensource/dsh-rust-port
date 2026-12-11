import type { ActiveAtToken, FileReferenceCandidate } from "../../../../../client-types/packages/context/file-reference/src/types.js";
export declare function activeAtToken(line: string, cursorCol: number): ActiveAtToken | undefined;
export declare function formatFileMention(candidate: FileReferenceCandidate, preserveQuote: boolean): string | undefined;
