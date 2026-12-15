<!-- Port of ChangesView in client-ui-forge/src/client/ChangesTab.tsx: the changes of a Session's checkout in a chosen
     scope, or of one change request, as one list of file sections under a toolbar that jumps between files and switches
     the layout. The view reads the changes when it opens, on each navigation, on refresh, and when the change request's
     head or the checkout's `branch` scope summary changes; a read keeps the previous changes on screen until it settles.
     The section handlers keep their identity while the view's target does (the original's memo on [reach, target]) and
     read the view's values when they run, as the original's `live` ref does; the original assigns that ref during each
     render, the port reads the values current when a handler runs. -->
<script>
  import clsx from 'clsx';
  import { untrack } from 'svelte';
  import { createSubscriber } from 'svelte/reactivity';
  import Button from '../../primitives/Button.svelte';
  import Modal from '../../primitives/Modal.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import ForwardSlot from '../../ForwardSlot.svelte';
  import {
    IconChevronsUpDownOutlineRegular, IconCompareSplitOutlineRegular, IconNowrapFillRegular, IconWorkspaceTreeOutlineRegular,
    IconWrapFillRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { assertNever } from '../../client-modules/packages/util/values/src/index.js';
  import { changedFileTree, filesInTreeOrder } from '../../client-modules/packages/experimental/client-ui-forge/src/client/file-tree.js';
  import { drawnLines, matchesHunks, revealGap, textLines } from '../../client-modules/packages/experimental/client-ui-forge/src/client/diff-rows.js';
  import { inFileOrder } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review-threads.js';
  import { restorable } from './restore.js';
  import { lensVersion } from './lens-version.js';
  import { sameReviewSource } from './review-queue.js';
  import { LENSES } from './review-controls.js';
  import { viewedStateOf } from './viewed-files.js';
  import { createHostViewed } from './host-viewed.svelte.js';
  import { SectionReach } from './section-reach.js';
  import { createLocalWrites } from './local-writes.svelte.js';
  import { createForgeCopy } from './forge-copy.svelte.js';
  import { createLensRun, foldedHunks } from './lens-filter.svelte.js';
  import { observeToolbarFold } from './toolbar-fold.js';
  import { createPlacedThreads, createThreadRead } from './thread-state.svelte.js';
  import {
    badgeOf, baseFailureOf, FAILURE, initiallyOpen, LARGE_FILE_LINES, pathTooltipOf, readChanges, restoreCopyOf, reviewSourceOf, shownBy,
    viewedSourceOf,
  } from './changes-view.js';
  import ChangeHeader from './ChangeHeader.svelte';
  import ChangesLoading from './ChangesLoading.svelte';
  import ChangesNotice from './ChangesNotice.svelte';
  import ChangesScopeMenu from './ChangesScopeMenu.svelte';
  import ChangedFilesMenu from './ChangedFilesMenu.svelte';
  import CommitMenu from './CommitMenu.svelte';
  import Counts from './Counts.svelte';
  import DiffFile from './DiffFile.svelte';
  import FileTreePane from './FileTreePane.svelte';
  import HideTestsSwitch from './HideTestsSwitch.svelte';
  import LensControl from './LensControl.svelte';
  import LensFilterMenu from './LensFilter.svelte';
  import LensMenu from './LensMenu.svelte';
  import LocalHeader from './LocalHeader.svelte';
  import OrphanReviews from './OrphanReviews.svelte';
  import RefreshGlyph from './RefreshGlyph.svelte';
  import SubmitReview from './SubmitReview.svelte';
  import ThreadList from './ThreadList.svelte';
  import ViewedProgress from './ViewedProgress.svelte';
  import ViewOptionsMenu from './ViewOptionsMenu.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';

  const NO_GAPS = new Map();
  const NO_FOLDS = new Map();
  const NO_PATHS = new Set();
  const NO_ANNOTATIONS = new Map();
  /** The toolbar row's close action, which has no menu to close. */
  function noop() {}

  const props = $props();
  // One derived per tab fact, so a new tab object with equal facts changes nothing downstream.
  const tab = $derived(props.tab);
  const visible = $derived(props.tab.visible);
  const tabId = $derived(props.tab.id);
  const navRevision = $derived(props.tab.navigation.revision);
  const navParams = $derived(props.tab.navigation.params);
  const signal = $derived(props.tab.signal);
  const tabActions = $derived(props.tab.actions);
  const source = $derived(props.source);
  const actions = $derived(props.actions);
  // The reads and reporter the effects below depend on, each by its identity, as the original's effect dependencies.
  const localDiff = $derived(props.localDiff);
  const changeRequestDiff = $derived(props.changeRequestDiff);
  const changeRequestViewed = $derived(props.changeRequestViewed);
  const report = $derived(props.report);
  // Every other prop the view passes on or closes over, by its identity, so an equal prop changes nothing downstream.
  const addReviewToInput = $derived(props.addReviewToInput);
  const addThreadToInput = $derived(props.addThreadToInput);
  const changeRequestCommits = $derived(props.changeRequestCommits);
  const changeRequestReview = $derived(props.changeRequestReview);
  const changeRequestReviewWrite = $derived(props.changeRequestReviewWrite);
  const changeRequestText = $derived(props.changeRequestText);
  const changesLens = $derived(props.changesLens);
  const copyPath = $derived(props.copyPath);
  const createChangeRequest = $derived(props.createChangeRequest);
  const diffBases = $derived(props.diffBases);
  const localCommits = $derived(props.localCommits);
  const localText = $derived(props.localText);
  const localWrite = $derived(props.localWrite);
  const openFile = $derived(props.openFile);
  const openLink = $derived(props.openLink);
  const quoteCopy = $derived(props.quoteCopy);
  const reconnect = $derived(props.reconnect);
  const renderSlot = $derived(props.renderSlot);
  const reviewQueue = $derived(props.reviewQueue);
  const setFileViewed = $derived(props.setFileViewed);
  const submitReview = $derived(props.submitReview);
  const useExtensions = $derived(props.useExtensions);
  const useLenses = $derived(props.useLenses);
  const useStore = $derived(props.useStore);
  const viewedFiles = $derived(props.viewedFiles);
  const state = $derived(props.snapshot?.state ?? null);
  const entry = $derived(source.kind === 'change' ? state?.changeRequests.find(item => item.url === source.url) : undefined);
  const copy = createForgeCopy(() => [props.t, source.kind === 'change' ? source.url : null, entry?.forge ?? null]);
  const t = $derived(copy.current.t);
  const hostCopy = $derived(copy.current.host);
  const queue = $derived(reviewQueue(tab));
  // As useSyncExternalStore with the queue's status: the view reads the queue again only when its status changes.
  const statusWatchers = new WeakMap();
  const reviewState = $derived.by(() => {
    const records = queue;
    let watch = statusWatchers.get(records);
    if (watch === undefined) {
      watch = createSubscriber((update) => {
        let last = records.getStatus();
        return records.subscribe(() => {
          const next = records.getStatus();
          if (next === last) return;
          last = next;
          update();
        });
      });
      statusWatchers.set(records, watch);
    }
    watch();
    return records.getSnapshot();
  });
  let reviewOpen = $state(false);
  let reviewBusy = $state(false);
  $effect(() => { if (!visible) reviewOpen = false; });
  let reviewRunning = false;
  let reviewError = $state(null);
  // A submission completes on the queue and reads of the view it started in, as the original's render closures do, even
  // when the view is handed another queue while it is under way.
  const publishReview = async (url, request, complete) => {
    const owned = queue;
    const submit = submitReview;
    if (reviewRunning || !owned.begin(request)) return t('review.saveFailed');
    reviewRunning = true;
    reviewBusy = true;
    reviewError = null;
    try {
      const response = await submit(url, request);
      if (!response.ok || (!response.value.ok && response.value.code === 'unknown')) {
        reviewError = t('review.unknown');
        return t('review.unknown');
      }
      const result = response.value;
      if (!result.ok) {
        owned.finish(false);
        const message = result.code === 'stale' ? t('review.stale') : result.code === 'unsupported'
          ? t('review.unsupported') : t('review.failed', { message: result.message });
        reviewError = message;
        return message;
      }
      if (!complete(result.url)) return t('review.unknown');
      if (request.kind === 'review') report('review.submitted', { tone: 'success' });
      else report('review.published', { tone: 'success', params: hostCopy });
      if (request.kind === 'review') reviewOpen = false;
      return undefined;
    } catch (_error) {
      reviewError = t('review.unknown');
      return t('review.unknown');
    } finally {
      reviewRunning = false;
      reviewBusy = false;
    }
  };
  // Every write that may have changed the threads reads them again; writes run one at a time, so a write that starts a
  // pending review settles before the next write looks for one.
  let reviewRevision = $state(0);
  let writing = Promise.resolve();
  /** Send one write after the earlier ones; undefined once the host took it, else its message and whether its outcome is unknown. */
  const sendWrite = (url, write) => {
    const run = async () => {
      const response = await changeRequestReviewWrite(url, write);
      if (!response.ok) {
        if (response.error.code === 'forgePanel/not-bound') {
          return { message: t('thread.writeFailed', { message: response.error.message }), unknown: false };
        }
        reviewRevision += 1;
        return { message: t('thread.writeUnknown'), unknown: true };
      }
      const result = response.value;
      if (result.ok) {
        reviewRevision += 1;
        return undefined;
      }
      switch (result.code) {
        case 'unsupported': return { message: t('thread.writeUnsupported'), unknown: false };
        case 'failed':
          reviewRevision += 1;
          return { message: t('thread.writeFailed', { message: result.message }), unknown: false };
        case 'stale': return { message: t('thread.writeStale'), unknown: false };
        case 'unknown':
          reviewRevision += 1;
          return { message: t('thread.writeUnknown'), unknown: true };
        default: return assertNever(result.code, 'ForgeReviewWriteResult.code');
      }
    };
    const next = writing.then(run, run);
    writing = next;
    return next;
  };
  const writeReview = async (url, write) => (await sendWrite(url, write))?.message;
  const choices = $derived(useStore(store => store.byTab[tabId]));
  let wanted = $state.raw(null);
  let treeState = $state.raw({ query: '', collapsed: {}, selected: null });
  let treePosition = $state('left');
  let treeWidth = $state(0);
  // The lens's labels set the least width of the tree they sit above.
  let lensWidth = $state(0);
  const treeId = $props.id();
  let chosen = $state.raw({});
  // Each navigation applies once; its file, if it names one, opens and scrolls into view.
  $effect(() => {
    const current = choices, revision = navRevision, params = navParams, store = actions, id = tabId;
    untrack(() => {
      if (current?.navigated === revision) return;
      store.navigated(id, revision);
      const lensParam = params !== undefined && 'lens' in params ? params.lens : undefined;
      if (lensParam !== undefined) store.filtered(id, lensParam);
      const path = params !== undefined && 'path' in params ? params.path : undefined;
      if (path === undefined) return;
      treeState = { ...treeState, selected: path };
      chosen = { ...chosen, [path]: true };
      wanted = { path, center: null };
    });
  });
  // The tab's choices end with its record.
  $effect(() => {
    const aborted = signal, store = actions, id = tabId;
    const unmounted = new AbortController();
    aborted.addEventListener('abort', () => { store.forget(id); }, { once: true, signal: unmounted.signal });
    return () => { unmounted.abort(); };
  });
  let attempt = $state(0);
  $effect(() => {
    const bound = tabActions;
    return untrack(() => bound.bindCommands({ refresh: () => { attempt += 1; } }));
  });
  const scope = $derived(choices?.scope ?? 'branch');
  const base = $derived(choices?.base ?? null);
  const chosenCommits = $derived(choices?.commits ?? null);
  const lens = $derived(choices?.lens ?? 'all');
  const hideTests = $derived(choices?.hideTests ?? false);
  // The branch local changes show in place of the Session's checked-out one; a change request view has none.
  const localHead = $derived(source.kind === 'local' ? choices?.head ?? null : null);
  const headRef = $derived(localHead?.ref ?? null);
  // The Session's own checkout names no head, so its scopes keep the identity they had before heads.
  const localScope = $derived.by(() => {
    const shown = headRef === null ? {} : { head: headRef };
    return scope === 'branch' ? { kind: 'branch', ...shown, base: base?.ref ?? null, commits: chosenCommits } : { kind: scope, ...shown };
  });
  // Other plugins contribute to the Session's own local changes; another head shows without their slots and annotations.
  const target = $derived(localHead === null ? props.target : null);
  const changeCommits = $derived(source.kind === 'change' ? chosenCommits : null);
  const changeUrlOf = $derived(source.kind === 'change' ? source.url : '');
  const listChangeCommits = $derived.by(() => {
    const read = changeRequestCommits, url = changeUrlOf;
    return listSignal => read(url, listSignal);
  });
  const baseRef = $derived(base?.ref ?? null);
  const listLocalCommits = $derived.by(() => {
    const read = localCommits, shownHead = headRef, shownBase = baseRef;
    return listSignal => read(shownHead, shownBase, listSignal);
  });
  const split = $derived(choices?.split ?? true);
  const wrap = $derived(choices?.wrap ?? true);
  // A read starts once the panel state arrives and again when what it describes moves. A change request's read also
  // waits for the first status of the panel stream, which names the head the Host reads at, unless no provider serves it
  // or its first poll failed; until then the entry may show a snapshot the Host kept from an earlier stream.
  const pending = $derived(entry !== undefined && entry.ref !== null && entry.update === null);
  const head = $derived(pending ? null : entry?.snapshot?.headSha ?? '');
  // An accepted review change the host announced, from any plugin, reads a change request's viewed marks again.
  const hostRevision = $derived(entry?.reviewRevision ?? 0);
  const version = $derived(state === null ? null : source.kind === 'local' ? `${scope}\n${JSON.stringify(state.local)}`
    : head === null ? null : `${head}\n${hostRevision}`);
  const headCommit = $derived(state !== null && state.checkout.state === 'ready' ? state.checkout.checkout.commit : null);
  // The commits change with the head of a change request, with the local HEAD, branch, or base, and on a refresh.
  const commitsVersion = $derived(`${attempt}\n${source.kind === 'local'
    ? `${headRef ?? ''}\n${baseRef ?? ''}\n${headCommit ?? ''}\n${JSON.stringify(state?.local ?? null)}` : head ?? ''}`);
  const dataKey = $derived(source.kind === 'local' ? JSON.stringify(localScope) : `change\n${JSON.stringify(changeCommits)}`);
  let loaded = $state.raw(null);
  let failure = $state.raw(null);
  // Names the read the inputs ask for; it is in flight until `finished` matches it.
  const read = $derived(version === null ? null : `${dataKey}\n${navRevision}\n${attempt}\n${version}`);
  let finished = $state(null);
  // A change request read refused because the head moved past its status stays in flight until a status later than the
  // one the read started with arrives; one that arrived during the read starts the next read at once.
  const statusAt = $derived(entry?.update?.fetchedAt ?? null);
  let latestStatusAt = untrack(() => statusAt);
  $effect(() => { latestStatusAt = statusAt; });
  let refused = $state.raw(null);
  const waiting = $derived(refused !== null && refused.read === read && refused.statusAt === statusAt);
  // The refresh whose read finished last; until the read of a later refresh finishes, reads skip the viewed marks the
  // host keeps, which marks changed on the code host itself leave unchanged.
  let finishedAttempt = untrack(() => attempt);
  $effect(() => {
    // The original effect's dependencies; `finished` is read as the run finds it.
    const shown = visible, id = tabId, store = actions, asked = read, held = waiting, from = source, scoped = localScope;
    const owner = localHead, commits = changeCommits, at = head, tried = attempt, key = dataKey;
    const reads = { localDiff, changeRequestDiff, changeRequestViewed };
    void refused;
    return untrack(() => {
      if (!shown || asked === null || asked === finished || held) return;
      const controller = new AbortController();
      const readAt = latestStatusAt;
      const fresh = finishedAttempt !== tried;
      void readChanges(from, scoped, owner, commits, at, fresh, reads, controller.signal).then((result) => {
        if (controller.signal.aborted) return;
        if (!result.ok && result.error.code === 'forgePanel/stale-head') {
          refused = { read: asked, statusAt: readAt };
          failure = null;
          return;
        }
        // The worktree that had the shown branch checked out is gone, so the tab falls back to the branch's commits, read
        // again because what it loaded for the `branch` scope counted that worktree's files.
        if (!result.ok && result.error.code === 'forgePanel/no-working-tree') {
          finished = null;
          loaded = null;
          store.rooted(id, null);
          return;
        }
        finishedAttempt = tried;
        finished = asked;
        if (result.ok) {
          loaded = { key, data: result.value };
          failure = null;
          // A worktree added or removed since the branch was listed decides which scopes the branch has.
          if (result.value.kind === 'local' && owner !== null && result.value.worktree !== owner.worktree) {
            store.rooted(id, result.value.worktree);
          }
        } else {
          failure = { key, code: result.error.code };
        }
      });
      return () => { controller.abort(); };
    });
  });
  const data = $derived(loaded !== null && loaded.key === dataKey ? loaded.data : null);
  // Threads show only while they were read at the head of the latest status and, for the whole change request, at the
  // head the shown diff was read at, so their positions number the shown files.
  const prHead = $derived(pending ? null : entry?.snapshot?.headSha ?? null);
  const prAuthor = $derived(entry?.snapshot?.author ?? null);
  const threadRead = createThreadRead(() => ({ visible, url: source.kind === 'change' ? source.url : null, head: prHead,
    updatedAt: entry?.snapshot?.updatedAt ?? null, statusAt, attempt, revision: reviewRevision + hostRevision, read: changeRequestReview }));
  const review = $derived.by(() => {
    const thread = threadRead.current.review;
    return data?.kind === 'change' && thread !== null && thread.headSha === prHead
      && (data.commits !== null || data.headSha === prHead) ? thread : null;
  });
  const placed = createPlacedThreads(() => review,
    () => data?.kind === 'change' ? { head: prHead ?? '', end: data.headSha, commits: data.commits } : null);
  let threadList = $state.raw({ open: false, filter: 'unresolved', claim: false });
  let threadsToggle = $state(null);
  let focus = $state.raw(null);
  const allFiles = $derived(filesInTreeOrder(changedFileTree(data?.files ?? [])));
  // A Host filter lens keeps files only once its result for the shown files arrived; until then every file shows.
  const extensions = $derived(useExtensions(current => current.state));
  const descriptions = $derived(useLenses(current => current));
  const hostLenses = $derived(extensions?.lenses ?? null);
  const chosenLens = $derived(choices?.filterLens ?? null);
  const activeEntry = $derived(chosenLens === null ? null : hostLenses?.find(item => item.id === chosenLens) ?? null);
  const activeLens = $derived(activeEntry?.id ?? null);
  const lensSource = $derived(data === null ? null
    : data.kind === 'local' ? { kind: 'local', scope: data.scope } : { kind: 'change', url: data.url, commits: data.commits });
  const filesVersion = $derived(data === null ? null : lensVersion(data.files));
  let lensAttempt = $state(0);
  const lensRun = createLensRun(() => ({
    visible, lens: activeEntry, source: lensSource, version: filesVersion, attempt: lensAttempt, open: changesLens,
  }));
  const run = $derived(lensRun.current.run);
  const kept = $derived(run.kind === 'ready' ? run.files : null);
  const files = $derived(allFiles.filter(file => shownBy(file, lens, hideTests, kept)));
  const lensCounts = $derived(Object.fromEntries(LENSES.map(item => [item, allFiles.filter(file => shownBy(file, item, hideTests, kept)).length])));
  const lensTitle = (id) => {
    const described = descriptions.find(item => item.id === id);
    return described === undefined ? id : described.title();
  };
  // The described lenses come in their described order, then the lenses no Client plugin describes, by their identity.
  const lensChoices = $derived.by(() => {
    const offered = hostLenses ?? [];
    const { resultOf } = lensRun.current;
    return [
      ...descriptions.flatMap(item => offered.filter(lensEntry => lensEntry.id === item.id)),
      ...offered.filter(lensEntry => !descriptions.some(item => item.id === lensEntry.id)),
    ].map((lensEntry) => {
      const result = resultOf(lensEntry);
      const count = result === undefined ? null : allFiles.filter(file => shownBy(file, lens, hideTests, result)).length;
      return { id: lensEntry.id, title: lensTitle(lensEntry.id), count };
    });
  });
  const chosenChoice = $derived(lensChoices.find(item => item.id === activeLens) ?? null);
  // A lens the Host withdrew, as when its plugin unloaded, stops filtering; the reader is told once.
  const withdrawn = $derived(chosenLens !== null && hostLenses !== null && activeEntry === null ? chosenLens : null);
  $effect(() => {
    const gone = withdrawn, store = actions, id = tabId, reporter = report;
    if (gone === null) return;
    untrack(() => {
      store.filtered(id, null);
      reporter('filterLens.removed', { params: { lens: lensTitle(gone) } });
    });
  });
  const chooseLens = (next) => { actions.filtered(tabId, next); };
  // The hunks each kept file folds stay folded until the reader shows them for that file; a new result folds again.
  let unfolded = $state.raw({ kept: null, paths: new Set() });
  const shownPaths = $derived(unfolded.kept === kept ? unfolded.paths : NO_PATHS);
  const foldTitle = $derived(chosenChoice?.title ?? '');
  const folds = $derived.by(() => {
    if (kept === null) return NO_FOLDS;
    const map = new Map();
    for (const file of allFiles) {
      const keep = kept[file.path];
      if (keep === undefined || shownPaths.has(file.path)) continue;
      const hunks = foldedHunks(file.hunks, keep);
      if (hunks.size > 0) map.set(file.path, { hunks, lens: foldTitle });
    }
    return map;
  });
  const annotations = $derived((localHead === null ? props.annotations : undefined) ?? NO_ANNOTATIONS);
  // Annotations wait for the Host's limit.
  const annotationLimit = $derived(extensions?.maxAnnotationsPerFile);
  const shownSource = $derived(data === null ? null : reviewSourceOf(data));
  const viewedKey = $derived(shownSource === null ? '' : viewedSourceOf(shownSource));
  const viewedWatchers = new WeakMap();
  const localMarks = $derived.by(() => {
    const store = viewedFiles;
    let watch = viewedWatchers.get(store);
    if (watch === undefined) {
      watch = createSubscriber(update => store.subscribe(update));
      viewedWatchers.set(store, watch);
    }
    watch();
    return store.marksOf(viewedKey);
  });
  const hostOwner = $derived(data?.kind === 'change' && data.viewed !== null
    ? { url: data.url, headSha: data.headSha, files: data.files, viewed: data.viewed } : null);
  const hostViewed = createHostViewed(() => hostOwner, () => setFileViewed, () => {
    const reporter = report, params = hostCopy;
    return (viewedFailure) => {
      if (viewedFailure.kind === 'stale') reporter('viewed.syncStale', { params });
      else if (viewedFailure.kind === 'unknown') reporter('viewed.syncUnknown', { params: { message: viewedFailure.message } });
      else reporter('viewed.syncFailed', { params: { ...params, message: viewedFailure.message } });
    };
  });
  const host = $derived(hostViewed.current);
  const marks = $derived(host?.marks ?? localMarks);
  // Files marked viewed at their current change, which the file tree draws subdued.
  const viewedPaths = $derived(new Set(files.filter(file => viewedStateOf(marks, file.path, file.digest) === 'viewed').map(file => file.path)));
  // The centered loader marks a first read; the toolbar's glyph turns only while shown changes are read again.
  const rereading = $derived(read !== null && finished !== read && data !== null);
  const failed = $derived(failure !== null && failure.key === dataKey ? failure.code : null);
  // Review marks can refresh while a file read is in flight. The commit supplies its text and the patch digests identify its gaps.
  const expansionSource = $derived(data?.kind === 'change'
    ? JSON.stringify([data.url, data.headSha, data.commits?.from, data.commits?.to, data.files.map(file => file.digest)])
    : data);
  let expansion = $state.raw({ source: null, texts: {}, open: {} });
  const current = $derived(expansion.source === expansionSource ? expansion : { source: expansionSource, texts: {}, open: {} });
  // Files whose new side was read ahead for highlighting in this comparison, each read at most once.
  let contextReads = { source: null, paths: new Set() };
  let revealed = $state.raw(new Set());
  // The line budget counts the files not marked viewed when the diff loads, so later marks leave it unchanged. A file stays
  // collapsed while it is marked viewed unless the reader expands it; a file whose change differs from its mark expands
  // like an unmarked one.
  const initial = $derived.by(() => {
    const shown = allFiles;
    return untrack(() => initiallyOpen(shown, marks));
  });
  // Sampled in the update that changes allFiles, as the original's memo is, even while a filter leaves it unread.
  $effect.pre(() => { initial; });
  const expandedByDefault = file => initial.has(file.path) && viewedStateOf(marks, file.path, file.digest) !== 'viewed';
  const isExpanded = file => chosen[file.path] ?? expandedByDefault(file);
  const sections = new Map();
  let scrollport = null;
  const reach = new SectionReach();
  const attachScrollport = (element) => {
    scrollport = element;
    reach.attach(element);
    return () => {
      scrollport = null;
      reach.attach(null);
    };
  };
  const attachToolbar = row => observeToolbarFold(row);
  // A short final file cannot align with the viewport top; retain its jump until the reader scrolls away.
  let jumpPosition = null;
  $effect(() => {
    const shown = visible, want = wanted, owner = data, all = allFiles, layer = lens, tests = hideTests, keep = kept;
    const store = actions, id = tabId;
    untrack(() => {
      if (!shown || want === null || owner === null) return;
      // A file the layer, the test switch, or the filter lens hides is shown before the view scrolls to it.
      const hidden = all.find(file => file.path === want.path && !shownBy(file, layer, tests, keep));
      if (hidden !== undefined) {
        if (layer !== 'all') store.lensed(id, 'all');
        if (tests && hidden.layer === 'test') store.toggledTests(id);
        if (keep !== null && !Object.hasOwn(keep, hidden.path)) store.filtered(id, null);
        return;
      }
      // The browser's scroll anchoring keeps the section in place while the sections above it draw their lines.
      const section = sections.get(want.path);
      section?.scrollIntoView({ block: 'start' });
      // A thread the reader opened from the thread list or a file's unresolved count centers inside its file, which the
      // jump expanded and revealed; the jump ends here, so a later jump to the file stops at its header.
      const { center } = want;
      if (center !== null) {
        const card = [...section?.querySelectorAll('[data-forge-thread]') ?? []].find(element => element.dataset.forgeThread === center.id);
        card?.scrollIntoView({ block: 'center' });
        if (center.focus) card?.focus({ preventScroll: true });
      }
      if (scrollport !== null) jumpPosition = { data: owner, top: scrollport.scrollTop };
      wanted = null;
    });
  });
  const refresh = () => { attempt += 1; };
  const localWrites = createLocalWrites(() => ({ localWrite: localWrite, report: report, reread: refresh, rereading }));
  const writes = $derived(localWrites.current);
  // Staging and restoring act on the `unstaged` scope and unstaging on `staged`; in the other scopes a write could leave
  // the shown diff unchanged. Writes reach the Session's own checkout only, so another head offers none.
  const writeSide = $derived(data?.kind === 'local' && data.head === null && (data.scope.kind === 'unstaged' || data.scope.kind === 'staged')
    ? data.scope.kind : undefined);
  const root = $derived(state !== null && state.checkout.state === 'ready' ? state.checkout.checkout.root : null);
  // A chosen base branch that is gone or shares no history with HEAD offers the automatic fork point instead.
  const baseFailure = $derived(baseFailureOf(failed, source.kind === 'local' && scope === 'branch' ? base : null, t));
  // Configuration reads may recover after the user fixes Git settings or raises the output limit.
  const message = $derived(failed === null ? undefined : FAILURE[failed]);
  const changeUrl = $derived(source.kind === 'change' ? entry?.snapshot?.url ?? source.url : null);
  // A head that is gone offers the Session's own checkout instead of a retry.
  const headMissing = $derived(failed === 'forgePanel/head-missing' && localHead !== null);
  const failureText = $derived(baseFailure ?? (headMissing ? t('diff.headMissing', { head: localHead.name }) : t(message ?? 'diff.error')));
  const retry = $derived(baseFailure === undefined && !headMissing && (message === undefined || failed === 'forgePanel/filter-config-failed'));
  // The action a failure offers in place of a retry, or null.
  const fallback = $derived(baseFailure !== undefined ? 'base' : headMissing ? 'head'
    : failed === 'forgePanel/commits-missing' || failed === 'forgePanel/commits-not-linear' ? 'commits' : null);

  /** Change the expansion of the comparison `source` while the view still shows it. */
  const update = (shownSource, change) => {
    if (untrack(() => expansionSource) !== shownSource) return;
    const previous = untrack(() => expansion);
    expansion = change(previous.source === shownSource ? previous : { source: shownSource, texts: {}, open: {} });
  };
  const expand = (owner, file, index, gapExpansion) => {
    const path = file.path, shownSource = untrack(() => expansionSource);
    // The text as the view shows it, before the reveal below.
    const held = untrack(() => current).texts[path];
    update(shownSource, value => ({ ...value, open: { ...value.open, [path]: revealGap(value.open[path], index, gapExpansion) } }));
    if (held !== undefined) return;
    update(shownSource, value => ({ ...value, texts: { ...value.texts, [path]: 'loading' } }));
    const reading = owner.kind === 'local' ? localText(owner.scope, path) : changeRequestText(owner.url, owner.headSha, path);
    void reading.then((result) => {
      const lines = result.ok ? textLines(result.value) : undefined;
      if (lines !== undefined && matchesHunks(lines, file.hunks)) {
        update(shownSource, value => ({ ...value, texts: { ...value.texts, [path]: lines } }));
        return;
      }
      if (result.ok) report('toast.expandStale');
      else report('toast.expandFailed', { params: { message: result.error.message } });
      update(shownSource, (value) => {
        const { [path]: _text, ...texts } = value.texts;
        const { [path]: _open, ...open } = value.open;
        return { ...value, texts, open };
      });
    });
  };
  /**
   * Read a local file's new side ahead of any expansion, once per comparison, so its rows can be highlighted with the
   * lines before them. A change request's files are not read for this, since each read costs a request to the code host.
   */
  const readContext = (owner, file) => {
    const path = file.path, shownSource = untrack(() => expansionSource);
    if (owner.kind !== 'local') return;
    if (contextReads.source !== shownSource) contextReads = { source: shownSource, paths: new Set() };
    if (contextReads.paths.has(path)) return;
    contextReads.paths.add(path);
    void localText(owner.scope, path).then((result) => {
      const lines = result.ok ? textLines(result.value) : undefined;
      // A read that fails or no longer matches leaves the file as it is, and an expansion reads it again and says why.
      if (lines === undefined || !matchesHunks(lines, file.hunks)) return;
      update(shownSource, value => value.texts[path] !== undefined ? value : { ...value, texts: { ...value.texts, [path]: lines } });
    });
  };
  const fileActions = (owner, file) => {
    const list = [{ label: 'diff.copyPath', run: () => { copyPath(file.path); } }];
    if (file.status !== 'deleted') {
      if (owner.kind === 'local') {
        // The path names the Session's own working tree, which holds another head's file in another version or not at all.
        const checkoutRoot = root, open = openFile;
        if (owner.head === null && checkoutRoot !== null && open !== undefined) {
          list.push({ label: 'diff.openFileInSidebar', run: () => { open(`${checkoutRoot}/${file.path}`); } });
        }
      } else {
        const url = owner.fileUrls[file.path];
        if (url !== undefined) list.push({ label: 'diff.openFileInBrowser', run: () => { openLink(url); } });
      }
    }
    // The header's writes again, for a narrow pane on a device without hover, where the header hides them.
    const { write, writing: busy } = writes;
    if (writeSide === 'unstaged') {
      list.push({ label: 'diff.stageFile', separated: true, disabled: busy, run: () => { write('stage', [file]); } });
      if (restorable(file)) list.push({ label: 'diff.restoreFileMenu', disabled: busy, run: () => { write('restore', [file]); } });
    } else if (writeSide === 'staged') {
      list.push({ label: 'diff.unstageFile', separated: true, disabled: busy, run: () => { write('unstage', [file]); } });
    }
    return list;
  };

  // A review addresses the head commit, so it is submitted from the view of the whole change request. A pending review on
  // the code host is submitted or discarded there; without one, the summary and any comment drafts kept in the browser are
  // published as one review.
  const pendingReview = $derived(review?.pendingReview ?? null);
  const finishWrite = async (send, done) => {
    if (reviewRunning) return;
    reviewRunning = true;
    reviewBusy = true;
    reviewError = null;
    try {
      const writeFailure = await send();
      if (writeFailure !== undefined) {
        reviewError = writeFailure;
        return;
      }
      report(done, { tone: 'success' });
      reviewOpen = false;
    } finally {
      reviewRunning = false;
      reviewBusy = false;
    }
  };
  const submitForm = (owner, pendingShown) => {
    const owned = queue;
    const send = sendWrite;
    const latest = owned.getSnapshot();
    if (pendingShown === null) {
      void publishReview(owner.url, { kind: 'review', headSha: owner.headSha, event: latest.event,
        body: latest.body, comments: latest.comments.map(item => item.comment) }, url => owned.finish(true, url));
      return;
    }
    // The submission is kept as the write to reconcile until the host answers, so an unknown outcome blocks another
    // submission, which would otherwise publish a second review once the pending review no longer reads.
    void finishWrite(async () => {
      if (!owned.begin({ kind: 'review', headSha: owner.headSha, event: latest.event, body: latest.body, comments: [] })) {
        return t('review.saveFailed');
      }
      const refusal = await send(owner.url, { kind: 'submit-pending', headSha: owner.headSha, review: pendingShown.id,
        event: latest.event, body: latest.body });
      if (refusal === undefined) {
        if (!owned.finish(true)) report('review.saveFailed');
        return undefined;
      }
      if (!refusal.unknown) owned.finish(false);
      return refusal.message;
    }, 'review.submitted');
  };
  const discardForm = (owner, pendingShown) => pendingShown === null ? undefined : () => {
    void finishWrite(() => writeReview(owner.url, { kind: 'discard-pending', headSha: owner.headSha, review: pendingShown.id }), 'review.discarded');
  };

  /** Add a comment to the pending review on the code host at the head the comment was selected on. */
  const addPending = (selection) => {
    if (selection.source.kind !== 'change') return Promise.resolve(t('review.stale'));
    const { path, side, startLine, endLine, body } = selection.comment;
    return writeReview(selection.source.url, { kind: 'add-pending', headSha: selection.source.headSha, comment: { path, side, startLine, endLine, body } });
  };
  /** Report a reference or receipt removed from the view and offer to put it back where it was. */
  // Undo puts the record back in the queue it was removed from, as the original's closure holds it.
  const reportRemoved = (removed) => {
    const owned = queue, notify = report;
    notify('review.recordRemoved', { tone: 'success', undo: () => { if (!owned.restoreRecord(removed)) notify('toast.undoFailed'); } });
  };
  const recordActions = $derived({
    source: shownSource ?? (source.kind === 'local'
      ? reviewSourceOf({ kind: 'local', files: [], scope: localScope, head: localHead, worktree: localHead?.worktree ?? null, base: null, omitted: 0 })
      : { kind: 'change', url: source.url, headSha: '', commits: changeCommits }),
    records: queue, addToInput: addReviewToInput, openLink: openLink, quoteCopy: quoteCopy, onRemoved: reportRemoved,
  });
  const absentPaths = $derived([...new Set([...reviewState.comments, ...reviewState.records.map(item => item.selection)]
    .filter(item => sameReviewSource(item.source, recordActions.source)).map(item => item.comment.path))]
    .filter(path => !data?.files.some(file => file.path === path)));

  // Thread groups keep their identity across renders that change neither the threads nor what their cards share, so only
  // the sections whose threads changed redraw.
  const url = $derived(data?.kind === 'change' ? data.url : null);
  const family = $derived(entry?.forge?.forge ?? null);
  const threadActions = $derived.by(() => {
    const shown = review, shownUrl = url, author = prAuthor, addToInput = addThreadToInput, quoting = quoteCopy;
    const open = openLink, forge = family, readText = changeRequestText, focused = focus;
    if (shown === null || shownUrl === null) return null;
    return {
      author,
      addToInput: (thread, range) => addToInput(thread, shownUrl, range),
      quoteCopy: quoting,
      openLink: open,
      forge,
      readText: (commit, path) => readText(shownUrl, commit, path),
      inputFailed: () => { report(quoting?.failed ?? 'thread.inputFailed'); },
      focused,
      writes: {
        write: write => writeReview(shownUrl, { ...write, headSha: shown.headSha }),
        reviewStarted: shown.pendingReview !== null,
        canReview: shown.viewerCanReview,
      },
    };
  });
  const placedThreads = $derived(placed.current);
  const fileThreads = $derived(new Map(threadActions === null ? []
    : [...placedThreads.files].map(([path, group]) => [path, { ...group, actions: threadActions }])));
  /** Show a file's next unresolved thread in display order after the one last shown, or its first. */
  const nextThread = (path) => {
    const order = inFileOrder(placedThreads.entries.filter(({ thread }) => thread.path === path && !thread.resolved),
      allFiles.find(file => file.path === path));
    const next = order[(order.findIndex(({ thread }) => thread.id === focus?.id) + 1) % order.length];
    if (next !== undefined) openThread(next, false);
  };
  /** Close the thread list at the reader's request and return the focus to its toggle. */
  const closeThreadList = () => {
    threadList = { ...threadList, open: false };
    threadsToggle?.focus();
  };
  /**
   * Show a thread: all commits for a thread the chosen ones do not hold, whose diff holds the file of every thread with a
   * position at the head, then its file, with the thread unfolded and centered; `focusCard` moves the focus to it. A
   * thread on a file the shown changes lack opens on the host.
   */
  const openThread = ({ thread, place }, focusCard) => {
    if (place.kind === 'elsewhere') actions.committed(tabId, null);
    else if (!allFiles.some(file => file.path === thread.path)) {
      const link = thread.comments[0]?.url ?? null;
      if (link !== null) openLink(link);
      return;
    }
    focus = { id: thread.id, revision: (focus?.revision ?? 0) + 1 };
    revealed = new Set([...revealed, thread.path]);
    jump(thread.path, { id: thread.id, focus: focusCard });
  };
  const jump = (path, center = null) => {
    treeState = { ...treeState, selected: path };
    chosen = { ...chosen, [path]: true };
    wanted = { path, center };
  };
  /**
   * The file being read: the file last jumped to while the scroll stays there, else the first file whose section still
   * reaches below the viewport top, so the gap between two cards at the top belongs to the file after it; past the last
   * section, the last file.
   */
  const currentIndex = (viewport) => {
    const remembered = jumpPosition;
    const index = remembered !== null && remembered.data === data && remembered.top === viewport.scrollTop
      ? files.findIndex(file => file.path === treeState.selected) : -1;
    if (index >= 0) return index;
    const top = viewport.getBoundingClientRect().top;
    const reading = files.findIndex((file) => {
      const section = sections.get(file.path);
      return section !== undefined && section.getBoundingClientRect().bottom > top + 1;
    });
    return reading >= 0 ? reading : Math.max(0, files.length - 1);
  };
  /** Whether a key press belongs to a field, a comment, a menu, or a text selection rather than to the file list. */
  const typing = (container, origin) => {
    const selection = window.getSelection();
    // A target other than an element has no `closest`, so it counts as typing.
    return !container.contains(origin)
      || origin.closest?.('input, textarea, select, [contenteditable]:not([contenteditable="false"]), [data-forge-comment], [role="menu"]') !== null
      || (selection !== null && !selection.isCollapsed);
  };
  const navigateFiles = (event) => {
    if (!visible || event.defaultPrevented || event.isComposing
      || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey
      || (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight')) return;
    const viewport = event.currentTarget;
    if (typing(viewport, event.target)) return;
    const index = currentIndex(viewport);
    event.preventDefault();
    event.stopPropagation();
    const next = files[index + (event.key === 'ArrowRight' ? 1 : -1)];
    if (next === undefined) return;
    viewport.focus({ preventScroll: true });
    jump(next.path);
  };
  /** Mark a file viewed and collapse it, keeping its header in view, or clear its mark and expand it. */
  const markViewed = (owner, file, viewed) => {
    if (host !== null) {
      if (!host.mark(file.path, viewed)) return;
    } else if (!viewedFiles.mark(viewedKey, owner.files, file.path, viewed)) {
      report('viewed.saveFailed');
      return;
    }
    const section = sections.get(file.path);
    const viewport = scrollport;
    if (viewed && section !== undefined && viewport !== null
      && section.getBoundingClientRect().top < viewport.getBoundingClientRect().top) wanted = { path: file.path, center: null };
    // A new mark collapses the file through its default; clearing a mark expands it.
    const { [file.path]: _choice, ...rest } = chosen;
    chosen = viewed ? rest : { ...rest, [file.path]: true };
  };
  /** The shown file whose section holds an element or a text node, if any. */
  const fileAt = (node) => {
    // A text node has no `closest`, so its parent element answers.
    const section = node?.closest?.('[data-forge-diff-file]') ?? node?.parentElement?.closest('[data-forge-diff-file]');
    const path = section?.getAttribute('data-forge-diff-file');
    return files.find(file => file.path === path);
  };
  // `V` marks or clears the file being read, from anywhere in the tab except fields, comments, and menus: the file holding
  // the focus, else the one holding the text cursor, as after clicking its code, else the file at the top.
  const toggleViewed = (event) => {
    const viewport = scrollport;
    if (!visible || event.defaultPrevented || event.isComposing || event.altKey || event.ctrlKey || event.metaKey
      || event.key.toLowerCase() !== 'v' || viewport === null || data === null || typing(event.currentTarget, event.target)) return;
    const file = fileAt(event.target) ?? fileAt(window.getSelection()?.anchorNode) ?? files[currentIndex(viewport)];
    if (file === undefined) return;
    event.preventDefault();
    markViewed(data, file, viewedStateOf(marks, file.path, file.digest) !== 'viewed');
  };

  const handlers = $derived.by(() => {
    const shownTarget = target;
    return {
      toggle: (file) => {
        const byDefault = expandedByDefault(file);
        chosen = { ...chosen, [file.path]: !(chosen[file.path] ?? byDefault) };
      },
      reveal: (path) => { revealed = new Set([...revealed, path]); },
      expand: (file, index, gapExpansion) => {
        const owner = data;
        if (owner !== null) expand(owner, file, index, gapExpansion);
      },
      readContext: (file) => {
        const owner = data;
        if (owner !== null) readContext(owner, file);
      },
      view: (file, viewed) => {
        const owner = data;
        if (owner !== null) markViewed(owner, file, viewed);
      },
      write: (file, kind) => { writes.write(kind, [file]); },
      actions: (file) => {
        const owner = data;
        return owner === null ? [] : fileActions(owner, file);
      },
      section: (path, element) => {
        if (element === null) sections.delete(path);
        else sections.set(path, element);
      },
      nextThread: (path) => { nextThread(path); },
      reach,
      annotation: (path, item) => shownTarget === null ? null : renderSlot('forge.diff.line.annotation',
        { target: shownTarget, path, annotation: item.annotation }, { entryKey: item.source }),
      fileMenu: (file, dismiss) => shownTarget === null ? null : renderSlot('forge.changes.file.menu', { target: shownTarget, file, dismiss }),
      unfold: (path) => {
        const shownKept = kept;
        unfolded = { kept: shownKept, paths: new Set([...(unfolded.kept === shownKept ? unfolded.paths : []), path]) };
      },
    };
  });
  const reviewStarted = $derived(pendingReview !== null);
  const publishingBlocked = $derived(reviewState.uncertain !== null);
  // Comments on a commit range or on local changes go to the input only; a whole change request also takes comments on the
  // code host: into its pending review once the threads say the user may review, and on their own while the user has no
  // pending review, since GitHub refuses a single comment beside one and the view keeps one rule for every host.
  const whole = $derived(data?.kind === 'change' && data.commits === null);
  const queueable = $derived(whole && review?.viewerCanReview === true);
  const single = $derived(whole && pendingReview === null);
  const fileReview = $derived.by(() => {
    const shown = shownSource, addToInput = addReviewToInput, quoting = quoteCopy, records = queue;
    const open = openLink, started = reviewStarted, blocked = publishingBlocked, queues = queueable, publishes = single;
    const shownTarget = target;
    if (shown === null) return undefined;
    return {
      source: shown,
      addToInput,
      quoteCopy: quoting,
      renderActions: owner => shownTarget === null ? null : renderSlot('forge.diff.comment.actions', { target: shownTarget, ...owner }),
      records, openLink: open, reviewStarted: started,
      onQuoted: (selection) => { if (!records.recordAgent(selection)) report('review.saveFailed'); },
      onRemoved: (removed) => { reportRemoved(removed); },
      publishingBlocked: blocked,
      ...queues ? { queue: selection => addPending(selection) } : {},
      ...publishes ? {
        publish: selection => selection.source.kind === 'change'
          ? publishReview(selection.source.url, { kind: 'comment', headSha: selection.source.headSha, comment: selection.comment },
            link => records.published(selection, link))
          : Promise.resolve(t('review.stale')),
      } : {},
    };
  });
  const navigator = $derived({
    files, state: treeState, t, viewed: viewedPaths,
    filter: (query) => { treeState = { ...treeState, query }; },
    toggle: (path) => { treeState = { ...treeState, collapsed: { ...treeState.collapsed, [path]: treeState.collapsed[path] !== true } }; },
    jump,
    ...review === null ? {} : { threadCounts: placedThreads.unresolved },
  });
  // The toolbar collapses every file while any is expanded, as the files on screen show, and expands every file otherwise.
  const anyExpanded = $derived(files.some(isExpanded));
  const expansionLabel = $derived(t(anyExpanded ? 'diff.collapseAll' : 'diff.expandAll'));
  const toggleExpansion = () => { chosen = Object.fromEntries(files.map(file => [file.path, !anyExpanded])); };
  const toggleSplit = () => { actions.toggledSplit(tabId); };
  const toggleWrap = () => { actions.toggledWrap(tabId); };
  const toggleTests = () => { actions.toggledTests(tabId); };
  const treeAction = $derived(t(treePosition === 'left' ? 'diff.moveFileTreeRight' : treePosition === 'right' ? 'diff.hideFileTree' : 'diff.showFileTreeLeft'));
  const totals = $derived.by(() => {
    let additions = 0;
    let deletions = 0;
    for (const file of files) {
      additions += file.additions;
      deletions += file.deletions;
    }
    return { additions, deletions, binary: false };
  });
  const viewedCount = $derived(files.filter(file => viewedStateOf(marks, file.path, file.digest) === 'viewed').length);
  const treeShown = $derived(allFiles.length > 0 && treePosition !== 'hidden');
  const lensProps = $derived({ lens, counts: lensCounts, hideTests, choose: (next) => { actions.lensed(tabId, next); }, t });
  const hasCommitMenu = $derived(!(source.kind === 'local' && scope !== 'branch'));
  const bulk = $derived(writeSide === undefined ? null : {
    label: t(writeSide === 'unstaged' ? 'diff.stageAll' : 'diff.unstageAll'),
    disabled: writes.writing || files.length === 0,
    run: () => { writes.write(writeSide === 'unstaged' ? 'stage' : 'unstage', files); },
  });
  const toolbarSlot = $derived(target === null ? null : renderSlot('forge.changes.toolbar', { target, form: 'bar', close: noop }));
</script>
{#snippet commitMenu()}<CommitMenu chosen={chosenCommits} {visible} list={source.kind === 'local' ? listLocalCommits : listChangeCommits} kept={source.kind === 'local' ? 'newest' : 'oldest'} version={commitsVersion} choose={(next) => { actions.committed(tabId, next); }} {t} />{/snippet}
{#snippet fallbackButton()}{#if fallback === 'base'}<Button size="sm" variant="outline" onClick={() => { actions.based(tabId, null); }}>{t('diff.useAutomaticBase')}</Button>{:else if fallback === 'head'}<Button size="sm" variant="outline" data-forge-head-own="" onClick={() => { actions.headed(tabId, null); }}>{t('diff.head.back')}</Button>{:else if fallback === 'commits'}<Button size="sm" variant="outline" onClick={() => { actions.committed(tabId, null); }}>{t('commits.showAll')}</Button>{/if}{/snippet}
{#snippet orphanRecords()}{#each absentPaths as path (path)}<OrphanReviews {path} actions={recordActions} {t} />{/each}{/snippet}
{#snippet menuPlugins(close)}{#if target !== null}{@const plugins = renderSlot('forge.changes.toolbar', { target, form: 'menu', close })}{#if plugins != null}<ForwardSlot request={plugins} />{/if}{/if}{/snippet}
{#snippet retryAction()}<Button size="sm" variant="outline" className={css.noticeAction} onClick={refresh}>{t('retry')}</Button>{/snippet}
{#snippet failureAction()}{#if retry}{@render retryAction()}{:else if fallback !== null}<span class={css.noticeAction}>{@render fallbackButton()}</span>{/if}{/snippet}
{#snippet lensAction()}<span class={css.noticeAction}>{#if run.code === 'forgePanel/lens-stale'}<Button size="sm" variant="outline" onClick={refresh}>{t('diff.refresh')}</Button>{:else}<Button size="sm" variant="outline" onClick={() => { lensAttempt += 1; }}>{t('retry')}</Button>{/if}<Button size="sm" variant="outline" onClick={() => { chooseLens(null); }}>{t('filterLens.clear')}</Button></span>{/snippet}
{#snippet restoreFooter()}<Button variant="outline" data-modal-autofocus onClick={writes.restoring.cancel}>{t('review.cancel')}</Button><Button variant="primary" onClick={writes.restoring.confirm}>{t('diff.restore.confirm')}</Button>{/snippet}
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class={css.root} data-forge-changes={source.kind} onkeydown={toggleViewed}>{#if source.kind === 'local'}<LocalHeader {state} {scope} head={localHead} {headMissing} {base} baseLabel={data?.kind === 'local' ? data.base : null} missing={failed === 'forgePanel/base-missing'} {visible} diffBases={diffBases} chooseHead={(next) => { actions.headed(tabId, next); }} choose={(next) => { actions.based(tabId, next); }} commitMenu={hasCommitMenu ? commitMenu : undefined} {bulk} createChangeRequest={createChangeRequest} {t} />{:else}<ChangeHeader url={source.url} {entry} openLink={openLink} {commitMenu} reviewCount={(pendingReview?.comments ?? 0) + reviewState.comments.length} reviewDisabled={data === null || changeCommits !== null} onReview={() => { reviewOpen = true; }} {t} />{/if}{#if !reviewOpen && reviewState.error !== null}<ChangesNotice>{t(reviewState.error === 'load' ? 'review.loadFailed' : 'review.saveFailed')}</ChangesNotice>{/if}{#if !reviewOpen && reviewState.uncertain !== null && !reviewBusy && source.kind === 'change'}<div class={css.reviewNotice} role="alert"><span>{t('review.unknown')}</span>{#if reviewState.uncertain.kind === 'comment'}<blockquote>{reviewState.uncertain.comment.body}</blockquote>{/if}<Button size="sm" variant="outline" onClick={() => { openLink(source.url); }}>{t('review.recheck')}</Button><Button size="sm" variant="outline" onClick={() => { queue.finish(false); reviewError = null; }}>{t('review.confirmRetry')}</Button></div>{/if}{#if !reviewOpen && reviewError !== null && reviewState.uncertain === null}<ChangesNotice>{reviewError}</ChangesNotice>{/if}<div class={css.toolbar} data-tree={treeShown ? treePosition : 'hidden'} style:--forge-tree-width={`${treeWidth}px`}>{#if treeShown}<div class={css.lensCell}><LensControl {...lensProps} need={(width) => { lensWidth = width; }} /></div>{/if}<div {@attach attachToolbar} class={css.toolbarMain}>{#if visible && source.kind === 'local' && (localHead === null || localHead.worktree !== null)}<ChangesScopeMenu {scope} choose={(next) => { actions.scoped(tabId, next); }} {t} />{/if}{#if visible}<span class={css.filesSlot}><ChangedFilesMenu {...navigator} loading={data === null && failed === null} visible /></span>{/if}{#if visible && allFiles.length > 0}<span class={css.lensMenu}><LensMenu {...lensProps} visible /></span>{/if}{#if allFiles.length > 0}<span class={css.foldTests}><HideTestsSwitch hidden={hideTests} toggle={toggleTests} {t} /></span>{/if}{#if visible && allFiles.length > 0 && lensChoices.length > 0}<span class={activeLens === null ? css.foldTests : css.lensSlot}><LensFilterMenu lenses={lensChoices} chosen={chosenChoice} {run} choose={chooseLens} visible {t} /></span>{/if}<span class={css.spacer} data-fold-spacer=""></span><span class={css.foldPlugins}>{#if toolbarSlot != null}<ForwardSlot request={toolbarSlot} />{/if}</span>{#if review !== null && (review.threads.length > 0 || review.truncated)}<button bind:this={threadsToggle} type="button" class={css.threadsToggle} aria-pressed={threadList.open} data-forge-threads-toggle="" aria-label={t('thread.listAria', { count: review.threads.length })} onclick={() => { threadList = { ...threadList, open: !threadList.open, claim: !threadList.open }; }}>{t('thread.list')}<span class={css.threadsTotal}>{review.threads.length}</span></button>{/if}<span class={css.progressSlot}><ViewedProgress viewed={viewedCount} total={files.length} {t} /></span>{#if files.length > 0}<span class={clsx(css.totals, css.foldViews)}><Counts file={totals} {t} /></span>{/if}<span class={css.tools}><Tooltip label={t('diff.refresh')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={clsx(css.tool, css.foldRefresh)} aria-label={t('diff.refresh')} use:attach {...events({ onclick: refresh })}><RefreshGlyph busy={rereading} size={16} /></button>{/snippet}</Tooltip><Tooltip label={expansionLabel} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={clsx(css.tool, css.foldViews)} data-expanded={anyExpanded ? '' : undefined} aria-label={expansionLabel} disabled={files.length === 0} use:attach {...events({ onclick: toggleExpansion })}><IconChevronsUpDownOutlineRegular /></button>{/snippet}</Tooltip><Tooltip label={t(split ? 'diff.unified' : 'diff.split')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={clsx(css.tool, css.foldViews)} aria-pressed={split} aria-label={t('diff.splitAria')} use:attach {...events({ onclick: toggleSplit })}><IconCompareSplitOutlineRegular className={css.compareIcon} /></button>{/snippet}</Tooltip><Tooltip label={t(wrap ? 'diff.nowrap' : 'diff.wrap')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={clsx(css.tool, css.foldViews)} aria-pressed={wrap} aria-label={t('diff.wrapAria')} use:attach {...events({ onclick: toggleWrap })}>{#if wrap}<IconNowrapFillRegular />{:else}<IconWrapFillRegular />{/if}</button>{/snippet}</Tooltip><span class={css.treeToggle}><Tooltip label={treeAction} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={css.tool} aria-label={treeAction} aria-expanded={treePosition !== 'hidden'} aria-controls={treeId} disabled={allFiles.length === 0} use:attach {...events({ onclick: () => { treePosition = treePosition === 'left' ? 'right' : treePosition === 'right' ? 'hidden' : 'left'; } })}><IconWorkspaceTreeOutlineRegular /></button>{/snippet}</Tooltip></span><ViewOptionsMenu {visible} options={{ anyExpanded, hasFiles: files.length > 0, toggleExpansion, split, toggleSplit, wrap, toggleWrap, hideTests: allFiles.length > 0 ? hideTests : undefined, toggleTests, refresh, lenses: allFiles.length > 0 && activeLens === null ? lensChoices : [], chooseLens, plugins: menuPlugins }} {t} /></span></div></div>{#if data !== null && failed !== null}<ChangesNotice action={failureAction}>{failureText}</ChangesNotice>{/if}{#if data?.kind === 'change' && data.localAhead !== null && data.localAhead > 0}<ChangesNotice>{t('diff.stale', { count: data.localAhead })}</ChangesNotice>{/if}{#if data?.kind === 'local' && data.omitted > 0}<ChangesNotice>{t('diff.omitted', { count: data.omitted })}</ChangesNotice>{/if}{#if run.kind === 'failed' && chosenChoice !== null}<ChangesNotice action={lensAction}>{run.code === 'forgePanel/lens-stale' ? t('filterLens.stale', { lens: chosenChoice.title }) : run.code === 'forgePanel/lens-interrupted' ? t('filterLens.interrupted', { lens: chosenChoice.title }) : t('filterLens.failed', { lens: chosenChoice.title, message: run.message })}</ChangesNotice>{/if}{#if data?.kind === 'change' && data.viewed?.kind === 'failed'}<ChangesNotice action={retryAction}>{t('viewed.readFailed', { message: data.viewed.message })}</ChangesNotice>{/if}{#if data?.kind === 'change' && threadRead.current.failure !== null}<ChangesNotice action={retryAction}>{t('thread.loadFailed', { message: threadRead.current.failure })}</ChangesNotice>{/if}{#if visible && data !== null && reviewOpen && data.kind === 'change' && data.commits === null}{@const owner = data}{@const pendingShown = pendingReview}<SubmitReview {queue} url={owner.url} headSha={owner.headSha} pending={pendingShown} events={review?.reviewEvents ?? null} busy={reviewBusy} error={reviewError} close={() => { reviewOpen = false; }} check={() => { openLink(owner.url); }} reconcile={() => { queue.finish(false); reviewError = null; }} submit={() => { submitForm(owner, pendingShown); }} discard={discardForm(owner, pendingShown)} {t} />{/if}<div class={css.body}>{#if data === null}{#if state === null && props.snapshot?.disconnected}<div class={css.centered}><span>{t('stream.failed')}</span><Button size="sm" variant="outline" onClick={reconnect}>{t('retry')}</Button></div>{:else if failed === null}<div class={css.files} aria-busy="true"><ChangesLoading {split} {t} /></div>{:else}<div class={css.centered} role="status"><span>{failureText}</span>{#if retry || changeUrl !== null || fallback !== null}<div class={css.actions}>{#if retry}<Button size="sm" variant="outline" onClick={refresh}>{t('retry')}</Button>{/if}{@render fallbackButton()}{#if changeUrl !== null}<Button size="sm" variant="outline" onClick={() => { openLink(changeUrl); }}>{t('diff.viewInBrowser')}</Button>{/if}</div>{/if}</div>{/if}{:else if data.files.length === 0}<div class={css.files}>{@render orphanRecords()}<div class={css.centered}>{t('diff.empty')}</div></div>{:else if files.length === 0}<div class={css.files}>{@render orphanRecords()}<div class={css.centered}>{t('lens.empty')}</div></div>{:else}{@const owner = data}<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex --><div {@attach attachScrollport} class={css.files} data-forge-changes-scroll="" role="region" aria-label={t('diff.allFiles', { count: files.length })} aria-keyshortcuts="ArrowLeft ArrowRight V" tabindex="0" onkeydown={navigateFiles} onscroll={(event) => { if (jumpPosition?.top !== event.currentTarget.scrollTop) jumpPosition = null; }}>{#each files as file (file.path)}{@const path = file.path}<DiffFile {visible} {file} review={fileReview} expanded={isExpanded(file)} large={drawnLines(file) > LARGE_FILE_LINES} revealed={revealed.has(path)} text={current.texts[path]} open={current.open[path] ?? NO_GAPS} {split} {wrap} badge={badgeOf(file, owner, t)} tooltip={pathTooltipOf(file, t)} threads={fileThreads.get(path)} annotations={annotations.get(path)} {annotationLimit} folded={folds.get(path)} drawNow={wanted !== null && wanted.center !== null && wanted.path === path} viewed={viewedStateOf(marks, path, file.digest)} viewedNote={host === null ? t('viewed.hint') : host.unavailable ? t('viewed.unavailable') : host.saving(path) ? t('viewed.saving') : t('viewed.hintHost')} viewedDisabled={host !== null && (host.unavailable || host.saving(path))} writes={writeSide} writing={writes.writing} {handlers} {t} />{/each}{@render orphanRecords()}</div>{/if}{#if allFiles.length > 0}<FileTreePane {...navigator} id={treeId} position={treePosition} least={lensWidth} onWidth={(width) => { treeWidth = width; }} />{/if}{#if review !== null && data?.kind === 'change' && threadList.open}<ThreadList entries={placedThreads.entries} files={allFiles} truncated={review.truncated} url={data.url} filter={threadList.filter} choose={(filter) => { threadList = { ...threadList, filter }; }} claim={threadList.claim} claimed={() => { threadList = { ...threadList, claim: false }; }} open={(threadEntry, covering) => { if (covering) threadList = { ...threadList, open: false }; openThread(threadEntry, covering); }} openLink={openLink} forge={family} close={closeThreadList} {t} />{/if}</div>{#if writes.restoring !== null}<Modal open tone="warning" title={t('diff.restore.title')} closeLabel={t('review.close')} onClose={writes.restoring.cancel} footer={restoreFooter}><p class={css.restoreText}>{t(restoreCopyOf(writes.restoring.file), { path: writes.restoring.file.path })}</p></Modal>{/if}</div>
