import type { PatchOperation } from "../../../../../client-types/packages/fs/fs-patch/src/types.js";
export declare class PatchParseError extends Error {
    readonly lineNumber: number;
    readonly reason: string;
    constructor(lineNumber: number, reason: string);
}
export declare function parsePatch(patch: string): PatchOperation[];
