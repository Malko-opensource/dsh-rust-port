// The plain parts of client-ui-forge/src/client/ChangesTab.tsx: copy keys, reads, and the sources and file facts the
// changes view draws from (ChangesView.svelte).
import { pathPartsOf } from '../../ported/packages/util/workspace-path/src/index.ts';
import { drawnLines } from '../../client-modules/packages/experimental/client-ui-forge/src/client/diff-rows.js';
import { hostViewedOf } from './host-viewed.svelte.js';
import { viewedStateOf } from './viewed-files.js';

/** Files whose hunks draw more lines show the large-file notice until revealed. */
export const LARGE_FILE_LINES = 1000;
/** Lines the files above may change before a file starts collapsed. */
const OPEN_LINES = 5000;

export const SCOPE_LABEL = {
  branch: 'diff.scope.branch',
  uncommitted: 'diff.scope.uncommitted',
  unstaged: 'diff.scope.unstaged',
  staged: 'diff.scope.staged',
};

export const SCOPE_NOTE = {
  uncommitted: 'diff.scopeNote.uncommitted',
  unstaged: 'diff.scopeNote.unstaged',
  staged: 'diff.scopeNote.staged',
};

/** Failures with their own message; any other failure offers a retry. */
export const FAILURE = {
  'forgePanel/not-a-checkout': 'checkout.none',
  'forgePanel/no-fork-point': 'diff.noForkPoint',
  'forgePanel/diff-too-large': 'diff.tooLarge',
  'forgePanel/filter-config-failed': 'diff.filterConfigFailed',
  'forgePanel/commits-missing': 'commits.missing',
  'forgePanel/commits-not-linear': 'commits.notLinear',
};

/** Git's name for the checked-out commit, shown for a checkout that has neither a branch nor a commit yet. */
export const GIT_HEAD = 'HEAD';

/** Failures of a chosen base branch, which offer the automatic fork point instead of a retry. */
const BASE_FAILURE = {
  'forgePanel/base-missing': 'diff.baseMissing',
  'forgePanel/no-fork-point': 'diff.baseUnrelated',
};

/**
 * Explain a failure of the `branch` scope that its chosen base branch caused.
 * @param failed - code of the failed read, or null.
 * @param base - branch the read compared with, or null for the automatic fork point and other scopes.
 * @param t - forge panel copy.
 * @returns the message naming the branch, or undefined for another failure or without a chosen branch.
 */
export function baseFailureOf(failed, base, t) {
  const key = failed === null ? undefined : BASE_FAILURE[failed];
  return key === undefined || base === null ? undefined : t(key, { base: base.name });
}

/**
 * Read the changes a view shows. The whole change request also reads the host's viewed marks at the head of the latest
 * status, beside the diff; marks read at another head refuse the read as the diff refuses a moved head.
 * @param source - local changes or a change request.
 * @param scope - local scope to read.
 * @param localHead - the branch the local scope shows in place of the Session's checked-out one, or null.
 * @param commits - chosen commits of a change request, or null for all of it.
 * @param head - head commit of the change request's latest status, or null.
 * @param fresh - whether the viewed marks are read from the code host although the host keeps some, as after a refresh.
 * @param reads - the Remote reads.
 * @param signal - cancellation of the reads.
 * @returns the changes, or why they could not be read.
 */
export async function readChanges(source, scope, localHead, commits, head, fresh, reads, signal) {
  if (source.kind === 'local') {
    const result = await reads.localDiff(scope, signal);
    if (!result.ok) return result;
    const { files, base, omitted, worktree } = result.value;
    return { ok: true, value: { kind: 'local', files, scope, head: localHead, worktree: worktree ?? null, base, omitted } };
  }
  const [result, marks] = await Promise.all([
    reads.changeRequestDiff(source.url, commits, signal),
    commits === null && head !== null && head !== '' ? reads.changeRequestViewed(source.url, head, fresh, signal) : Promise.resolve(null),
  ]);
  if (!result.ok) return result;
  if (marks !== null && !marks.ok && marks.error.code === 'forgePanel/stale-head') return marks;
  const { files, headSha, localAhead, fileUrls } = result.value;
  const viewed = hostViewedOf(marks, headSha);
  return { ok: true, value: { kind: 'change', files, url: source.url, headSha, commits, localAhead, fileUrls, viewed } };
}

/** The sentence that says what restoring a file of the `unstaged` scope does to it. */
export function restoreCopyOf(file) {
  return file.untracked ? 'diff.restore.untracked' : file.status === 'deleted' ? 'diff.restore.deleted' : 'diff.restore.modified';
}

/** The ref that identifies a comparison: the chosen base branch, or null for the automatic fork point and other scopes. */
function baseRefOf(scope) {
  return scope.kind === 'branch' ? scope.base : null;
}

/** The commits a local scope shows, or null for all of them and for scopes other than `branch`. */
function commitsOf(scope) {
  return scope.kind === 'branch' ? scope.commits : null;
}

/**
 * The source review comments on loaded changes record: the change request head, or the local scope with its base and,
 * for another branch than the Session's checked-out one, that branch with the worktree the changes were read in.
 */
export function reviewSourceOf(data) {
  if (data.kind === 'change') return { kind: 'change', url: data.url, headSha: data.headSha, commits: data.commits };
  const head = data.head === null ? undefined : { key: data.head.ref, name: data.head.name, root: data.worktree };
  return {
    kind: 'local', scope: data.scope.kind, base: data.base, baseRef: baseRefOf(data.scope), commits: commitsOf(data.scope),
    ...(head === undefined ? {} : { head }),
  };
}

/**
 * Identity of a diff source for viewed marks: the change request or local scope with its base ref and chosen commits,
 * and the head while it is not the Session's own checkout, whose marks keep the identity they had before heads.
 */
export function viewedSourceOf(source) {
  if (source.kind === 'change') return JSON.stringify(['change', source.url, source.commits]);
  const local = ['local', source.scope, source.baseRef, source.commits];
  return JSON.stringify(source.head === undefined ? local : [...local, source.head.key]);
}

/**
 * The files that start expanded: every file not marked viewed until those above it change more than {@link OPEN_LINES} lines.
 * @param files - every file in display order.
 * @param marks - the viewed marks when the files loaded.
 * @returns the paths of the expanded files.
 */
export function initiallyOpen(files, marks) {
  const open = new Set();
  let above = 0;
  for (const file of files) {
    if (above > OPEN_LINES) break;
    if (viewedStateOf(marks, file.path, file.digest) === 'viewed') continue;
    open.add(file.path);
    above += drawnLines(file);
  }
  return open;
}

/** Whether a file shows under a layer while test files hide or not, and among the files a filter lens keeps when one applies. */
export function shownBy(file, lens, hideTests, kept = null) {
  return !(hideTests && file.layer === 'test') && (lens === 'all' || file.layer === lens)
    && (kept === null || Object.hasOwn(kept, file.path));
}

/** What a rename badge names: the old file name, or the old path when only the directory changed. */
function renamedFrom(previous, path) {
  const name = pathPartsOf(previous).name;
  return name === pathPartsOf(path).name ? previous : name;
}

/** The hover text of a file's path: both paths of a renamed file, else the path. */
export function pathTooltipOf(file, t) {
  return file.status === 'renamed' && file.previousPath !== null ? t('diff.renamedPath', { from: file.previousPath, path: file.path }) : file.path;
}

/** The badge after a path: how the file changed, and whether a branch view's file is untracked. */
export function badgeOf(file, data, t) {
  const parts = [];
  if (file.status === 'added') parts.push(t('diff.newFile'));
  else if (file.status === 'deleted') parts.push(t('diff.deletedFile'));
  else if (file.status === 'renamed' && file.previousPath !== null) parts.push(t('diff.renamed', { from: renamedFrom(file.previousPath, file.path) }));
  if (file.untracked && data.kind === 'local' && data.scope.kind === 'branch') parts.push(t('diff.badgeUncommitted'));
  return parts.join(' · ');
}
