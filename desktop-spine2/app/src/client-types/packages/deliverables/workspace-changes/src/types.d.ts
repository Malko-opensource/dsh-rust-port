import type { SessionId } from "../../../../../gateway/declarations/packages/core/session/src/types.js";
export interface WorkspaceChangedFile {
    path: string;
    display: string;
    added: number;
    deleted: number;
    binary?: true;
    oversized?: true;
}
export interface WorkspaceChangesSummary {
    turn: number;
    cwd: string;
    files: WorkspaceChangedFile[];
    total: number;
    added: number;
    deleted: number;
    snapshot?: {
        before: string;
        after: string;
    };
}
export interface WorkspaceDiffHunk {
    oldStart: number;
    oldLines: number;
    newStart: number;
    newLines: number;
    lines: string[];
}
export type WorkspaceFileDiff = {
    kind: 'text';
    path: string;
    display: string;
    before: boolean;
    after: boolean;
    hunks: WorkspaceDiffHunk[];
    coarse: boolean;
} | {
    kind: 'binary';
    path: string;
    display: string;
} | {
    kind: 'oversized';
    path: string;
    display: string;
};
export interface WorkspaceChanges {
    summary(sessionId: SessionId, seq: number): WorkspaceChangesSummary | undefined;
    diff(sessionId: SessionId, seq: number, index: number, signal: AbortSignal): Promise<WorkspaceFileDiff | undefined>;
}
declare module "../../../../../gateway/declarations/packages/core/session/src/types.js" {
    interface SessionEventMap {
        'workspace/changes': {
            turn: number;
        };
    }
}
declare module "../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        workspaceChanges: WorkspaceChanges;
    }
}
