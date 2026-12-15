export interface PatchHunk {
    lineNumber: number;
    context?: string;
    oldLines: string[];
    newLines: string[];
    isEndOfFile: boolean;
}
export type PatchOperation = {
    kind: 'add';
    path: string;
    lineNumber: number;
    content: string;
} | {
    kind: 'delete';
    path: string;
    lineNumber: number;
} | {
    kind: 'update';
    path: string;
    lineNumber: number;
    moveTo?: string;
    hunks: PatchHunk[];
};
export interface HunkApplyFailure {
    hunkLineNumber: number;
    stage: 'context' | 'oldLines';
    searchStart: number;
    pattern: string[];
}
export type ApplyHunksResult = {
    ok: true;
    after: string;
} | {
    ok: false;
    failure: HunkApplyFailure;
};
