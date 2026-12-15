<!-- Port of ReviewPage in client-ui-forge/src/client/review-page/ReviewPage.tsx: the signed-in user's change requests beside
     the one the reader shows in full. The page reads its lists and the shown change request through Host streams that
     run only while it is mounted, keeps the reader's choices in its store, and shows one column at a time where the page
     is narrow. -->
<script>
  import clsx from 'clsx';
  import DetailPane from './DetailPane.svelte';
  import ReviewList from './ReviewList.svelte';
  import { createHostStream } from './host-stream.svelte.js';
  import { reviewListsComplete, reviewRepositories, scopeRepository } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-lists.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  const props = $props();
  const openLists = $derived(props.openLists);
  const openChangeRequest = $derived(props.openChangeRequest);
  const subscribeReset = $derived(props.subscribeReset);
  const refresh = $derived(props.refresh);
  const actionsFor = $derived(props.actionsFor);
  const actions = $derived(props.actions);
  const t = $derived(props.t);
  const locale = $derived(props.useLocale(value => value));
  const coarsePointer = $derived(props.useMediaQuery('(pointer: coarse)'));
  // Refreshes relative times once a minute.
  let now = $state(Date.now());
  $effect(() => {
    const timer = setInterval(() => { now = Date.now(); }, 60_000);
    return () => { clearInterval(timer); };
  });
  const selected = $derived(props.useStore(state => state.selected));
  const tab = $derived(props.useStore(state => state.tab));
  const listHidden = $derived(props.useStore(state => state.listHidden));
  const folded = $derived(props.useStore(state => state.folded));
  const scope = $derived(props.useStore(state => state.scope));
  const repository = $derived(scopeRepository(scope));
  const repositories = $derived(props.useStore(state => state.repositories));
  const query = $derived(props.useStore(state => state.query));
  const directOnly = $derived(props.useStore(state => state.directOnly));
  const view = $derived(props.useStore(state => state.view));
  const unseenQuotes = $derived(props.useStore(state => selected === null ? 0 : state.unseenQuotes[selected] ?? 0));
  const conversation = $derived(props.useStore(state => selected === null ? undefined : state.conversations[selected]));
  const onConversation = $derived.by(() => {
    const shown = selected, recorder = actions;
    return shown === null ? null : (sessionId) => { recorder.conversed(shown, sessionId); };
  });
  // A scope that names a host only narrows the lists of every repository on the page; one repository is read on its host.
  const listsKey = $derived(repository === null ? '' : JSON.stringify([repository.host, repository.owner, repository.name]));
  const openScoped = $derived.by(() => {
    const opener = openLists, scoped = repository;
    return (_key, signal) => opener(scoped, signal);
  });
  const lists = createHostStream(() => openScoped, () => listsKey, () => subscribeReset);
  const hostSettings = $derived(props.usePluginNavigation(value => value));
  // Lists read in one repository name only that one, so the repository menu's offer is recorded while they are read in all.
  const listsFrame = $derived(lists.current.frame);
  $effect(() => {
    const all = repository === null, frame = listsFrame, recorder = actions;
    if (all && frame !== undefined) recorder.listed(reviewRepositories(frame), reviewListsComplete(frame));
  });
  const detail = createHostStream(() => openChangeRequest, () => selected, () => subscribeReset);
  let refreshing = $state(false);
  const startRefresh = () => {
    if (refreshing) return;
    refreshing = true;
    void refresh().finally(() => { refreshing = false; });
  };
  const showChanges = $derived.by(() => {
    const recorder = actions;
    return () => { recorder.tabbed('changes'); };
  });
  const cardActions = $derived(selected === null ? null : actionsFor(selected, showChanges));
</script>
<div class={css.root} data-forge-review-page=""><div class={clsx(css.page, listHidden && css.pageListHidden, selected !== null && css.pageDetail)}><ReviewList
  frame={lists.current.frame} stopped={lists.current.stopped} {selected} {query} {scope} {repositories} {directOnly} {folded} {refreshing} {now}
  onSelect={(url) => { actions.select(url); }} onSearch={(value) => { actions.searched(value); }} onScope={(value) => { actions.scopedTo(value); }}
  onToggleDirect={() => { actions.toggledDirect(); }} {view} onView={(value) => { actions.viewed(value); }} onFold={(filter) => { actions.folded(filter); }}
  onRefresh={startRefresh} onRetry={lists.current.retry} copyText={props.copyText} onOpenSettings={hostSettings ? props.openHostSettings : undefined} {t} />{#if selected === null || cardActions === null || onConversation === null}<div class={clsx(css.detail, css.placeholder)}><div class={css.centered}><p class={css.emptyTitle}>{t('reviewPage.select')}</p><p class={css.emptyHint}>{t('reviewPage.selectHint')}</p></div></div>{:else}{#key selected}<DetailPane url={selected} read={detail.current} {tab} {listHidden} {now} {locale} {cardActions} conversationId={conversation} {onConversation} {unseenQuotes} {coarsePointer} page={props} />{/key}{/if}</div></div>
