import type { Branded } from "../../../util/brand/src/index.js";
export interface ForgeRepository {
    readonly forge: string;
    readonly host: string;
    readonly owner: string;
    readonly name: string;
}
export interface ChangeRequestRef {
    readonly repository: ForgeRepository;
    readonly number: number;
}
export type ChangeRequestKey = Branded<'ChangeRequestKey'>;
export type ChangeRequestState = 'open' | 'closed' | 'merged';
export type CheckState = 'pending' | 'success' | 'failure' | 'neutral' | 'skipped' | 'cancelled';
export type ForgeCheckId = Branded<'ForgeCheckId'>;
export interface ChangeRequestCheck {
    readonly name: string;
    readonly state: CheckState;
    readonly url: string | null;
    readonly workflow: string | null;
    readonly startedAt: string | null;
    readonly completedAt: string | null;
    readonly rerun: ForgeCheckId | null;
}
export type ChecksRollup = 'none' | 'pending' | 'success' | 'failure';
export type Mergeability = 'mergeable' | 'conflicting' | 'unknown';
export type ReviewDecision = 'approved' | 'changes-requested' | 'review-required' | 'none';
export type MergeMethod = 'merge' | 'squash' | 'rebase';
export type BranchUpdateMethod = 'merge' | 'rebase';
export type ReviewVerdict = 'approved' | 'changes-requested' | 'commented' | 'dismissed';
export interface ChangeRequestReviewer {
    readonly kind: 'user' | 'bot' | 'team';
    readonly login: string;
    readonly avatarUrl: string | null;
    readonly requested: boolean;
    readonly codeOwner: boolean;
    readonly verdict: ReviewVerdict | null;
    readonly reviewedSha: string | null;
}
export interface ChangeRequestIssue {
    readonly repository: ForgeRepository;
    readonly number: number;
    readonly title: string;
    readonly state: 'open' | 'closed';
    readonly url: string;
}
export interface ChangeRequestSnapshot {
    readonly ref: ChangeRequestRef;
    readonly url: string;
    readonly title: string;
    readonly state: ChangeRequestState;
    readonly draft: boolean;
    readonly author: string | null;
    readonly headBranch: string;
    readonly headSha: string;
    readonly baseBranch: string;
    readonly baseSha?: string;
    readonly additions: number;
    readonly deletions: number;
    readonly mergeability: Mergeability;
    readonly mergeReady: boolean;
    readonly mergeMethods: readonly MergeMethod[];
    readonly autoMerge?: ChangeRequestAutoMerge;
    readonly branchUpdates: readonly BranchUpdateMethod[];
    readonly reviewDecision: ReviewDecision;
    readonly reviewers: readonly ChangeRequestReviewer[];
    readonly reviewersTruncated: boolean;
    readonly canRequestReviews: boolean;
    readonly checks: readonly ChangeRequestCheck[];
    readonly checksRollup: ChecksRollup;
    readonly checksTruncated: boolean;
    readonly canRerunChecks: boolean;
    readonly unresolvedThreads: number;
    readonly threadsTruncated: boolean;
    readonly closingIssues: readonly ChangeRequestIssue[];
    readonly closingIssuesTruncated: boolean;
    readonly updatedAt: string;
    readonly closedAt: string | null;
}
export type ChangeRequestBrief = Pick<ChangeRequestSnapshot, 'ref' | 'url' | 'title' | 'state' | 'draft' | 'mergeability' | 'reviewDecision' | 'checksRollup'>;
export interface ForgeFailure {
    readonly code: 'not-found' | 'unauthenticated' | 'too-large' | 'stale' | 'rate-limited' | 'unsupported' | 'unavailable';
    readonly message: string;
}
export type ChangeRequestUpdate = {
    readonly key: ChangeRequestKey;
    readonly fetchedAt: number;
} & ({
    readonly snapshot: ChangeRequestSnapshot;
} | {
    readonly failure: ForgeFailure;
});
export type ChangeRequestBriefUpdate = {
    readonly key: ChangeRequestKey;
    readonly fetchedAt: number;
} & ({
    readonly brief: ChangeRequestBrief;
} | {
    readonly failure: ForgeFailure;
});
export interface ChangeRequestAutoMerge {
    readonly enabled: boolean;
    readonly method: MergeMethod | null;
    readonly enabledBy: string | null;
    readonly canEnable: boolean;
    readonly canDisable: boolean;
}
export type AutoMergeRequest = {
    readonly enabled: true;
    readonly method: MergeMethod;
    readonly headSha: string;
} | {
    readonly enabled: false;
};
export interface MergeRequest {
    readonly method: MergeMethod;
    readonly headSha: string;
}
export interface BranchUpdateRequest {
    readonly method: BranchUpdateMethod;
    readonly headSha: string;
}
export interface ForgeRerunRequest {
    readonly headSha: string;
}
export interface ForgeReviewersRequest {
    readonly reviewers: readonly Pick<ChangeRequestReviewer, 'kind' | 'login'>[];
}
export interface ForgeReviewerCandidate {
    readonly login: string;
    readonly name: string | null;
    readonly avatarUrl: string | null;
    readonly suggested: boolean;
}
export interface ForgeLineComment {
    readonly path: string;
    readonly side: 'L' | 'R';
    readonly startLine: number;
    readonly endLine: number;
    readonly body: string;
}
export type ForgeReviewRequest = {
    readonly headSha: string;
} & ({
    readonly kind: 'comment';
    readonly comment: ForgeLineComment;
} | {
    readonly kind: 'review';
    readonly event: ForgeReviewEvent;
    readonly body: string;
    readonly comments: readonly ForgeLineComment[];
});
export type ForgeThreadId = Branded<'ForgeThreadId'>;
export type ForgeCommentId = Branded<'ForgeCommentId'>;
export type ForgeReviewId = Branded<'ForgeReviewId'>;
export interface ForgeAnchor {
    readonly commit: string;
    readonly startLine: number;
    readonly endLine: number;
}
export interface ForgeCommentAuthor {
    readonly login: string;
    readonly avatarUrl: string | null;
    readonly bot: boolean;
}
export interface ForgeReviewComment {
    readonly id: ForgeCommentId;
    readonly author: ForgeCommentAuthor | null;
    readonly body: string;
    readonly createdAt: string;
    readonly pending: boolean;
    readonly url: string | null;
    readonly viewerCanEdit: boolean;
    readonly viewerCanDelete: boolean;
}
export interface ForgeReviewThread {
    readonly id: ForgeThreadId;
    readonly path: string;
    readonly side: 'L' | 'R';
    readonly subject: 'line' | 'file';
    readonly current: ForgeAnchor | null;
    readonly original: ForgeAnchor | null;
    readonly diffHunk: string | null;
    readonly resolved: boolean;
    readonly viewerCanReply: boolean;
    readonly viewerCanResolve: boolean;
    readonly comments: readonly ForgeReviewComment[];
}
export interface ForgePendingReview {
    readonly id: ForgeReviewId;
    readonly comments: number;
}
export interface ForgeReviewData {
    readonly headSha: string;
    readonly viewer: string | null;
    readonly threads: readonly ForgeReviewThread[];
    readonly truncated: boolean;
    readonly pendingReview: ForgePendingReview | null;
    readonly viewerCanReview: boolean;
    readonly reviewEvents: readonly ForgeReviewEvent[];
}
export type ForgeReviewEvent = 'comment' | 'approve' | 'request-changes';
export type ForgeReviewWrite = {
    readonly headSha: string;
} & ({
    readonly kind: 'reply';
    readonly thread: ForgeThreadId;
    readonly body: string;
    readonly pending: boolean;
} | {
    readonly kind: 'resolve';
    readonly thread: ForgeThreadId;
    readonly resolved: boolean;
} | {
    readonly kind: 'edit-comment';
    readonly comment: ForgeCommentId;
    readonly body: string;
} | {
    readonly kind: 'delete-comment';
    readonly comment: ForgeCommentId;
} | {
    readonly kind: 'add-pending';
    readonly comment: ForgeLineComment;
} | {
    readonly kind: 'submit-pending';
    readonly review: ForgeReviewId;
    readonly event: ForgeReviewEvent;
    readonly body: string;
} | {
    readonly kind: 'discard-pending';
    readonly review: ForgeReviewId;
});
export type ForgeReviewWriteResult = {
    readonly ok: true;
} | {
    readonly ok: false;
    readonly code: 'unsupported' | 'stale' | 'failed' | 'unknown';
    readonly message: string;
};
export type ForgeReviewChange = {
    readonly kind: 'write';
    readonly write: ForgeReviewWrite['kind'];
    readonly headSha: string;
} | {
    readonly kind: 'submit';
    readonly headSha: string;
} | {
    readonly kind: 'viewed';
    readonly path: string;
    readonly viewed: boolean;
    readonly headSha: string;
};
export type ForgeReviewResult = {
    readonly ok: true;
    readonly url: string;
} | {
    readonly ok: false;
    readonly code: 'unsupported' | 'stale' | 'failed' | 'unknown';
    readonly message: string;
};
export interface ForgeActionFailure {
    readonly code: 'unauthenticated' | 'stale' | 'failed' | 'unknown';
    readonly message: string;
}
export interface ForgeCommit {
    readonly sha: string;
    readonly parent: string | null;
    readonly title: string;
    readonly author: string | null;
    readonly authoredAt: string;
}
export interface ForgeCommitList {
    readonly headSha: string;
    readonly commits: readonly ForgeCommit[];
    readonly truncated: boolean;
}
export type ForgeViewedState = 'viewed' | 'unviewed' | 'dismissed';
export interface ForgeViewedFiles {
    readonly headSha: string;
    readonly files: Readonly<Record<string, ForgeViewedState>>;
    readonly truncated: boolean;
}
export interface ForgeViewedRequest {
    readonly path: string;
    readonly viewed: boolean;
    readonly headSha: string;
}
export type ForgeViewerFilter = 'review-requested' | 'authored' | 'involved';
export interface ForgeViewerCapability {
    readonly hosts: readonly string[];
    readonly filters: ReadonlySet<ForgeViewerFilter>;
    readonly maxItems: number;
}
export interface ForgeViewerSource extends ForgeViewerCapability {
    readonly forge: string;
}
export interface ForgeViewerQuery {
    readonly host: string;
    readonly filter: ForgeViewerFilter;
    readonly repository: Pick<ForgeRepository, 'owner' | 'name'> | null;
    readonly limit: number;
}
export interface ChangeRequestViewerReview {
    readonly verdict: ReviewVerdict;
    readonly reviewedSha: string | null;
}
export interface ChangeRequestSummary {
    readonly ref: ChangeRequestRef;
    readonly url: string;
    readonly title: string;
    readonly draft: boolean;
    readonly author: ForgeCommentAuthor | null;
    readonly headSha: string;
    readonly checksRollup: ChecksRollup;
    readonly reviewDecision: ReviewDecision;
    readonly viewerReview: ChangeRequestViewerReview | null;
    readonly viewerRequest: {
        readonly team: string | null;
    } | null;
    readonly updatedAt: string;
}
export interface ForgeViewerList {
    readonly viewer: string;
    readonly items: readonly ChangeRequestSummary[];
    readonly total: number;
}
export interface ChangeRequestDescription {
    readonly body: string;
    readonly labels: readonly ChangeRequestLabel[];
    readonly labelsTruncated: boolean;
    readonly images: Readonly<Record<string, string>>;
    readonly imagesExpireAt: string | null;
    readonly createdAt: string;
}
export interface ChangeRequestLabel {
    readonly name: string;
    readonly color: string | null;
}
export type ChangeRequestActivityItem = {
    readonly at: string;
    readonly actor: ForgeCommentAuthor | null;
} & ({
    readonly kind: 'comment';
    readonly body: string;
    readonly url: string | null;
} | {
    readonly kind: 'review';
    readonly verdict: ReviewVerdict;
    readonly body: string;
    readonly comments: number;
    readonly url: string | null;
} | {
    readonly kind: 'commit';
    readonly sha: string;
    readonly title: string;
} | {
    readonly kind: 'merged' | 'closed' | 'reopened' | 'ready-for-review' | 'converted-to-draft' | 'force-pushed';
} | {
    readonly kind: 'auto-merge-enabled' | 'auto-merge-disabled';
} | {
    readonly kind: 'review-requested';
    readonly reviewer: string | null;
} | {
    readonly kind: 'renamed';
    readonly from: string;
    readonly to: string;
} | {
    readonly kind: 'other';
    readonly text: string;
});
export interface ChangeRequestActivity {
    readonly items: readonly ChangeRequestActivityItem[];
    readonly truncated: boolean;
    readonly viewerCanComment: boolean;
}
export interface ForgeReadiness {
    readonly state: 'ready' | 'unauthenticated' | 'unavailable';
    readonly message: string | null;
    readonly signIn: {
        readonly command: string;
    } | null;
}
export type ChangeRequestNoun = 'pull-request' | 'merge-request';
export interface ForgeDescription {
    readonly forge: string;
    readonly label: string;
    readonly changeRequestNoun: ChangeRequestNoun;
}
export interface ForgeProvider {
    readonly forge: string;
    readonly hosts: readonly string[];
    readonly label: string;
    readonly changeRequestNoun: ChangeRequestNoun;
    readonly viewer?: ForgeViewerCapability;
    listForViewer?(query: ForgeViewerQuery, signal: AbortSignal): Promise<ForgeViewerList | ForgeFailure>;
    countForViewer?(host: string, signal: AbortSignal): Promise<ReadonlyMap<ForgeViewerFilter, number> | ForgeFailure>;
    readDescription?(ref: ChangeRequestRef, signal: AbortSignal): Promise<ChangeRequestDescription | ForgeFailure>;
    readActivity?(ref: ChangeRequestRef, signal: AbortSignal): Promise<ChangeRequestActivity | ForgeFailure>;
    addComment?(ref: ChangeRequestRef, body: string, signal: AbortSignal): Promise<ForgeActionFailure | undefined>;
    submitReview?(ref: ChangeRequestRef, request: ForgeReviewRequest, signal: AbortSignal): Promise<ForgeReviewResult>;
    readReview?(ref: ChangeRequestRef, headSha: string, signal: AbortSignal): Promise<ForgeReviewData | ForgeFailure>;
    writeReview?(ref: ChangeRequestRef, write: ForgeReviewWrite, signal: AbortSignal): Promise<ForgeReviewWriteResult>;
    repositoryFromRemote(url: string): ForgeRepository | undefined;
    changeRequestFromUrl(url: string): ChangeRequestRef | undefined;
    changeRequestUrl(ref: ChangeRequestRef): string;
    fetch(refs: readonly ChangeRequestRef[], signal: AbortSignal): Promise<ReadonlyMap<ChangeRequestKey, ChangeRequestSnapshot | ForgeFailure>>;
    fetchBriefs?(refs: readonly ChangeRequestRef[], signal: AbortSignal): Promise<ReadonlyMap<ChangeRequestKey, ChangeRequestBrief | ForgeFailure>>;
    readonly snapshotBatchSize?: number;
    readonly briefBatchSize?: number;
    fetchChecks?(ref: ChangeRequestRef, signal: AbortSignal): Promise<ChangeRequestSnapshot | ForgeFailure>;
    findByHead(repository: ForgeRepository, branch: string, signal: AbortSignal): Promise<readonly ChangeRequestRef[]>;
    readiness(host: string, signal: AbortSignal): Promise<ForgeReadiness>;
    markReady(ref: ChangeRequestRef, signal: AbortSignal): Promise<ForgeActionFailure | undefined>;
    merge(ref: ChangeRequestRef, request: MergeRequest, signal: AbortSignal): Promise<ForgeActionFailure | undefined>;
    setAutoMerge?(ref: ChangeRequestRef, request: AutoMergeRequest, signal: AbortSignal): Promise<ForgeActionFailure | undefined>;
    diff(ref: ChangeRequestRef, headSha: string, signal: AbortSignal, base?: string): Promise<string | ForgeFailure>;
    fileText(ref: ChangeRequestRef, commit: string, path: string, signal: AbortSignal): Promise<string | ForgeFailure>;
    fileUrl(ref: ChangeRequestRef, commit: string, path: string): string;
    commits?(ref: ChangeRequestRef, signal: AbortSignal): Promise<ForgeCommitList | ForgeFailure>;
    compare?(ref: ChangeRequestRef, base: string, head: string, signal: AbortSignal): Promise<string | ForgeFailure>;
    mergeBase?(ref: ChangeRequestRef, base: string, head: string, signal: AbortSignal): Promise<string | ForgeFailure>;
    viewedFiles?(ref: ChangeRequestRef, headSha: string, signal: AbortSignal): Promise<ForgeViewedFiles | ForgeFailure>;
    setViewed?(ref: ChangeRequestRef, request: ForgeViewedRequest, signal: AbortSignal): Promise<ForgeActionFailure | undefined>;
    rerunChecks?(ref: ChangeRequestRef, request: ForgeRerunRequest, signal: AbortSignal): Promise<ForgeActionFailure | undefined>;
    requestReviews?(ref: ChangeRequestRef, request: ForgeReviewersRequest, signal: AbortSignal): Promise<ForgeActionFailure | undefined>;
    reviewerCandidates?(ref: ChangeRequestRef, query: string, signal: AbortSignal): Promise<readonly ForgeReviewerCandidate[] | ForgeFailure>;
    updateBranch?(ref: ChangeRequestRef, request: BranchUpdateRequest, signal: AbortSignal): Promise<ForgeActionFailure | undefined>;
}
export interface ForgeRegistrationHandle {
    (): Promise<void>;
    replace(provider: ForgeProvider): void;
}
export type ChangeRequestListener = (update: ChangeRequestUpdate) => void;
export type ChangeRequestBriefListener = (update: ChangeRequestBriefUpdate) => void;
export interface ChangeRequestWatchOptions {
    readonly maxAgeMs?: number;
}
export interface ChangeRequestKnownState extends Pick<ChangeRequestBrief, 'state' | 'mergeability' | 'checksRollup'> {
    readonly fetchedAt: number;
}
export interface Config {
    activeIntervalMs?: number;
    idleIntervalMs?: number;
    maxBackoffMs?: number;
    fetchTimeoutMs?: number;
}
