import type { Branded } from "../../../util/brand/src/index.js";
import type { ChangeRequestRef, ChangeRequestSnapshot, ChangeRequestSummary, ChangeRequestUpdate, ForgeCommit, ForgeDescription, ForgeFailure, ForgeReadiness, ForgeRepository, ForgeViewerFilter } from "../../forge/src/types.js";
import type { SessionChangeRequest } from "../../forge-session/src/types.js";
export interface ForgeCheckout {
    readonly root: string;
    readonly branch: string | null;
    readonly linked: boolean;
    readonly commit: string | null;
}
export type ForgeCheckoutState = {
    readonly state: 'pending';
} | {
    readonly state: 'none';
} | {
    readonly state: 'failed';
    readonly message: string;
} | {
    readonly state: 'ready';
    readonly checkout: ForgeCheckout;
};
export interface ForgeSessionWorktree {
    readonly path: string;
    readonly branch: string;
    readonly from: string | null;
    readonly baseCommit: string;
    readonly repositoryRoot: string;
}
export type WorktreeRecord = {
    readonly action: 'request';
    readonly from: string | null;
    readonly name?: string;
} | {
    readonly action: 'cancel';
} | {
    readonly action: 'created';
    readonly worktree: ForgeSessionWorktree;
} | {
    readonly action: 'restoring';
} | {
    readonly action: 'restored';
};
export interface ForgeWorktreeRequest {
    readonly from: string | null;
    readonly name: string | null;
}
export interface ForgeWorktreeState {
    readonly request: ForgeWorktreeRequest | null;
    readonly created: ForgeSessionWorktree | null;
    readonly locked: boolean;
    readonly stepped: boolean;
    readonly cwd: string | null;
    readonly restoring: boolean;
}
export type ForgeWorktreeBlocker = 'not-git' | 'outside-writable-root' | 'read-only';
export interface ForgeWorktreeCreation {
    readonly phase: 'fetch' | 'prepare' | 'checkout';
    readonly branch: string;
    readonly from: string | null;
    readonly fetch: boolean;
    readonly held: boolean;
}
export interface ForgeWorktreeRestoration {
    readonly phase: 'prepare' | 'checkout';
}
export interface ForgeWorktreeFailure {
    readonly branch: string | null;
    readonly from: string | null;
    readonly fetch: boolean;
    readonly phase: 'fetch' | 'prepare' | 'checkout';
    readonly message: string;
    readonly exists: boolean;
}
export type ForgeWorktreeWaiting = 'creation' | 'restoration';
export interface ForgeMissingWorktree {
    readonly branchExists: boolean | null;
}
export interface ForgePanelWorktree {
    readonly editable: boolean;
    readonly blocker: ForgeWorktreeBlocker | null;
    readonly namePrefix: string;
    readonly request: ForgeWorktreeRequest | null;
    readonly created: ForgeSessionWorktree | null;
    readonly creation: ForgeWorktreeCreation | null;
    readonly failure: ForgeWorktreeFailure | null;
    readonly missing: ForgeMissingWorktree | null;
    readonly restoration: ForgeWorktreeRestoration | null;
    readonly waiting: ForgeWorktreeWaiting | null;
}
export type ForgeChangeRequestListState = Pick<ChangeRequestSnapshot, 'url' | 'title' | 'state' | 'draft' | 'checksRollup' | 'reviewDecision' | 'mergeability'> & {
    readonly number: number;
};
export type ForgeChangeRequestStatesFrame = {
    readonly type: 'baseline';
    readonly states: readonly ForgeChangeRequestListState[];
} | {
    readonly type: 'changed';
    readonly states: readonly ForgeChangeRequestListState[];
};
export interface ForgeReviewList {
    readonly items: readonly ChangeRequestSummary[] | null;
    readonly total: number;
    readonly fetchedAt: number | null;
    readonly failure: ForgeFailure | null;
}
export interface ForgeReviewRepository {
    readonly host: string;
    readonly owner: string;
    readonly name: string;
}
export interface ForgeReviewHost {
    readonly forge: string;
    readonly host: string;
    readonly viewer: string | null;
    readonly signIn: string | null;
    readonly lists: Partial<Readonly<Record<ForgeViewerFilter, ForgeReviewList>>>;
}
export interface ForgeReviewFrame {
    readonly hosts: readonly ForgeReviewHost[];
    readonly reading: boolean;
}
export interface ForgeReviewCountFrame {
    readonly reviewRequested: number | null;
}
export interface ForgeReviewChangeRequest {
    readonly url: string;
    readonly ref: ChangeRequestRef;
    readonly forge: ForgeDescription | null;
    readonly update: ChangeRequestUpdate | null;
    readonly snapshot: ChangeRequestSnapshot | null;
    readonly reviewRevision: number;
}
export interface ForgePanelChangeRequest extends SessionChangeRequest {
    readonly forge: ForgeDescription | null;
    readonly snapshot: ChangeRequestSnapshot | null;
    readonly reviewRevision: number;
}
export interface ForgePanelState {
    readonly directory: string;
    readonly checkout: ForgeCheckoutState;
    readonly repository: ForgeRepository | null;
    readonly readiness: ForgeReadiness | null;
    readonly changeRequests: readonly ForgePanelChangeRequest[];
    readonly worktree: ForgePanelWorktree;
    readonly local: ForgeLocalChanges | null;
}
export interface ForgeWorktreeBases {
    readonly current: ForgeBaseBranch | null;
    readonly defaults: readonly ForgeRemoteDefault[];
    readonly local: readonly ForgeBaseBranch[];
    readonly remotes: readonly ForgeRemoteBranches[];
}
export interface ForgeRemoteDefault extends ForgeBaseBranch {
    readonly remote: string;
}
export interface ForgeRemoteBranches {
    readonly name: string;
    readonly repository: string | null;
    readonly branches: readonly ForgeBaseBranch[];
}
export interface ForgeBaseBranch {
    readonly ref: string;
    readonly name: string;
    readonly worktree?: string;
}
export interface ForgeAutomaticBase {
    readonly name: string;
    readonly worktree: boolean;
}
export interface ForgeBaseBranches {
    readonly automatic: ForgeAutomaticBase | null;
    readonly remote: readonly ForgeBaseBranch[];
    readonly local: readonly ForgeBaseBranch[];
}
export interface ForgeCommitRange {
    readonly from: string;
    readonly to: string;
}
export type ForgeLocalScope = {
    readonly kind: 'branch';
    readonly head?: string;
    readonly base: string | null;
    readonly commits: ForgeCommitRange | null;
} | {
    readonly kind: 'uncommitted';
    readonly head?: string;
} | {
    readonly kind: 'unstaged';
    readonly head?: string;
} | {
    readonly kind: 'staged';
    readonly head?: string;
};
export interface ForgeDiffHunk {
    readonly oldStart: number;
    readonly oldLines: number;
    readonly newStart: number;
    readonly newLines: number;
    readonly lines: readonly string[];
}
export type ForgeDiffStatus = 'added' | 'deleted' | 'modified' | 'renamed';
export type ForgeFileLayer = 'interface' | 'implementation' | 'test';
export interface ForgeDiffFile {
    readonly path: string;
    readonly previousPath: string | null;
    readonly status: ForgeDiffStatus;
    readonly binary: boolean;
    readonly oversized: boolean;
    readonly untracked: boolean;
    readonly submodule: boolean;
    readonly additions: number;
    readonly deletions: number;
    readonly hunks: readonly ForgeDiffHunk[];
    readonly layer: ForgeFileLayer;
    readonly digest: string;
}
export interface ForgeLocalDiff {
    readonly base: string | null;
    readonly files: readonly ForgeDiffFile[];
    readonly omitted: number;
    readonly worktree?: string;
}
export interface ForgeLocalWriteFile {
    readonly path: string;
    readonly digest: string;
}
export type ForgeLocalWrite = {
    readonly kind: 'stage';
    readonly files: readonly ForgeLocalWriteFile[];
} | {
    readonly kind: 'unstage';
    readonly paths: readonly string[];
} | {
    readonly kind: 'restore';
    readonly files: readonly ForgeLocalWriteFile[];
} | {
    readonly kind: 'reindex';
    readonly tree: string;
    readonly paths: readonly string[];
};
export interface ForgeLocalWriteResult {
    readonly undo: string | null;
}
export interface ForgeChangeRequestDiff {
    readonly headSha: string;
    readonly files: readonly ForgeDiffFile[];
    readonly localAhead: number | null;
    readonly fileUrls: Readonly<Record<string, string>>;
}
export type ForgeLensId = Branded<'ForgeLensId'>;
export type ForgeLensFile = Pick<ForgeDiffFile, 'path' | 'previousPath' | 'status' | 'binary' | 'layer' | 'hunks' | 'digest'>;
export interface ForgeLineRange {
    readonly start: number;
    readonly end: number;
}
export interface ForgeLensKeep {
    readonly ranges?: {
        readonly old: readonly ForgeLineRange[];
        readonly new: readonly ForgeLineRange[];
    };
}
export interface ForgeLensResult {
    readonly files: Readonly<Record<string, ForgeLensKeep>>;
}
export type ForgeLensSource = {
    readonly kind: 'local';
    readonly scope: ForgeLocalScope;
} | {
    readonly kind: 'change';
    readonly ref: ChangeRequestRef;
    readonly headSha: string;
    readonly commits: ForgeCommitRange | null;
};
export interface ForgeLensInput {
    readonly source: ForgeLensSource;
    readonly files: readonly ForgeLensFile[];
    text(side: 'old' | 'new', path: string, signal: AbortSignal): Promise<string | null>;
    progress(done: number, total: number): void;
}
export interface ForgeLens {
    readonly id: ForgeLensId;
    readonly version: string;
    classify(input: ForgeLensInput, signal: AbortSignal): Promise<ForgeLensResult>;
}
export interface ForgeLensRequest {
    readonly source: {
        readonly kind: 'local';
        readonly scope: ForgeLocalScope;
    } | {
        readonly kind: 'change';
        readonly url: string;
        readonly commits: ForgeCommitRange | null;
    };
    readonly version: string;
    readonly lens: string;
}
export type ForgeLensFrame = {
    readonly kind: 'progress';
    readonly done: number;
    readonly total: number;
} | {
    readonly kind: 'result';
    readonly files: Readonly<Record<string, ForgeLensKeep>>;
};
export interface ForgeRegisteredLens {
    readonly id: string;
    readonly version: string;
}
export interface ForgeExtensionState {
    readonly lenses: readonly ForgeRegisteredLens[];
    readonly maxAnnotationsPerFile: number;
}
export interface ForgeLocalCommits {
    readonly headSha: string;
    readonly commits: readonly ForgeCommit[];
    readonly truncated: boolean;
}
export interface ForgeChangedFile {
    readonly path: string;
    readonly additions: number;
    readonly deletions: number;
    readonly binary: boolean;
}
export interface ForgeLocalChanges {
    readonly base: string;
    readonly files: readonly ForgeChangedFile[];
}
export interface Config {
    gitCommand?: string;
    gitTimeoutMs?: number;
    graceMs?: number;
    maxOutputBytes?: number;
    readinessTimeoutMs?: number;
    maxBranches?: number;
    worktreePrefix?: string;
    maxDiffBytes?: number;
    maxUntrackedFiles?: number;
    maxCachedDiffBytes?: number;
    maxCommits?: number;
    testPaths?: string[];
    interfacePaths?: string[];
    maxCachedReviewBytes?: number;
    reviewRefreshMs?: number;
    statusMaxAgeMs?: number;
    lensTimeoutMs?: number;
    maxLensReadBytes?: number;
    maxCachedLensBytes?: number;
    maxAnnotationsPerFile?: number;
    reviewListIntervalMs?: number;
    reviewCountIntervalMs?: number;
    reviewMaxBackoffMs?: number;
    reviewPageSize?: number;
}
declare module "../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'forgePanel/unrecognized-url': Record<string, never>;
        'forgePanel/session-started': Record<string, never>;
        'forgePanel/worktrees-unavailable': Record<string, never>;
        'forgePanel/invalid-branch': Record<string, never>;
        'forgePanel/invalid-name': Record<string, never>;
        'forgePanel/branch-exists': Record<string, never>;
        'forgePanel/no-worktree': Record<string, never>;
        'forgePanel/session-busy': Record<string, never>;
        'forgePanel/not-waiting': Record<string, never>;
        'forgePanel/restore-failed': Record<string, never>;
        'forgePanel/not-bound': Record<string, never>;
        'forgePanel/stale-head': Record<string, never>;
        'forgePanel/action-failed': Record<string, never>;
        'forgePanel/action-unknown': Record<string, never>;
        'forgePanel/not-a-checkout': Record<string, never>;
        'forgePanel/no-fork-point': Record<string, never>;
        'forgePanel/base-missing': Record<string, never>;
        'forgePanel/head-missing': Record<string, never>;
        'forgePanel/no-working-tree': Record<string, never>;
        'forgePanel/filter-config-failed': Record<string, never>;
        'forgePanel/diff-too-large': Record<string, never>;
        'forgePanel/checks-failed': Record<string, never>;
        'forgePanel/diff-failed': Record<string, never>;
        'forgePanel/commits-missing': Record<string, never>;
        'forgePanel/commits-not-linear': Record<string, never>;
        'forgePanel/local-stale': Record<string, never>;
        'forgePanel/local-path-replaced': Record<string, never>;
        'forgePanel/viewed-failed': Record<string, never>;
        'forgePanel/reviewers-failed': Record<string, never>;
        'forgePanel/description-failed': Record<string, never>;
        'forgePanel/activity-failed': Record<string, never>;
        'forgePanel/review-unsupported': Record<string, never>;
        'forgePanel/review-failed': Record<string, never>;
        'forgePanel/lens-missing': Record<string, never>;
        'forgePanel/lens-stale': Record<string, never>;
        'forgePanel/lens-failed': Record<string, never>;
    }
}
declare module "../../../../../gateway/declarations/packages/core/session/src/types.js" {
    interface PluginRecordMap {
        'plugin:client-ui-forge/worktree': WorktreeRecord;
    }
}
declare module "../../../../../gateway/declarations/packages/session/session-projection/src/types.js" {
    interface SessionProjectionMap {
        forgeWorktree: ForgeSessionWorktree | null;
    }
}
