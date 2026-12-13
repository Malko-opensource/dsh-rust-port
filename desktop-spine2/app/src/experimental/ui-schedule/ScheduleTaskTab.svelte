<!-- Port of packages/client/ui-schedule/src/client/ScheduleTaskTab.tsx: the task tab's body, one retained task's detail
     in the right Sidebar. The tab selects its task from the shared Host catalog by the navigation parameters it was
     opened with (or, restored, by the binding that navigation wrote) and renders the TaskDetail the Tasks page renders.
     When neither names a task, the body reports the catalog feedback until a read requested after the baseline for the
     current navigation succeeds without the task; the missing-task state then covers both cases. -->
<script>
  import { untrack } from 'svelte';
  import { IconClockOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import CatalogFeedback from './CatalogFeedback.svelte';
  import TaskDetail from './TaskDetail.svelte';
  import { createTaskDetail } from './task-detail.svelte.js';
  import { createTaskTabTarget } from './task-tab-target.svelte.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let props = $props();
  const uid = $props.id();
  const t = $derived(props.t);
  const tab = $derived(props.useTabInfo().tab);
  const tabId = $derived(tab.id);
  const tabKind = $derived(tab.kind);
  const tabContentId = $derived(tab.contentId);
  const sessionId = $derived(props.sessionId);
  const taskBindings = $derived(props.taskBindings);
  const onRetry = $derived(props.onRetry);
  const target = createTaskTabTarget(() => sessionId, () => tab, () => taskBindings);
  const catalog = $derived(props.useCatalog(snapshot => snapshot));
  const detail = createTaskDetail(() => props, () => catalog, () => target.params?.id, uid);
  const task = $derived(detail.task);
  const catalogRecord = $derived(detail.record);
  // A restored tab can appear with a task whose creation the last successful read has not seen yet, so the retained
  // records state that this tab's task is gone only from a read requested after the baseline for its current
  // navigation. The baseline is the request ordinal this tab observed when it started showing that navigation: the
  // navigation's revision moves it, while a restored tab whose binding is forgotten keeps the one it appeared with.
  const navigationRevision = $derived(target.navigated ? tab.navigation.revision : undefined);
  let stored = untrack(() => ({ revision: navigationRevision, request: catalog.readRequest }));
  const baseline = $derived.by(() => {
    if (stored.revision !== navigationRevision) stored = { revision: navigationRevision, request: untrack(() => catalog.readRequest) };
    return stored;
  });
  const baselineRequest = $derived(baseline.request);
  const answered = $derived(catalog.settled && catalog.readSettled > baseline.request);
  $effect(() => {
    // The retained records leave this tab without a task and no read requested after that baseline has succeeded: ask
    // for one, naming the baseline ordinal.
    const retry = onRetry, request = baselineRequest;
    if (task === undefined && !answered) untrack(() => { void retry(request); });
  });
  const navigationSessionId = $derived(target.navigation?.sessionId);
  const navigationId = $derived(target.navigation?.id);
  $effect(() => {
    void navigationSessionId; void navigationId;
    const bindings = taskBindings, session = sessionId, layout = { id: tabId, kind: tabKind, contentId: tabContentId };
    untrack(() => {
      const navigation = target.navigation;
      if (navigation === undefined) return;
      bindings.write(session, layout, navigation);
    });
  });
  $effect(() => {
    // A binding this tab cannot resolve against a read that succeeded after the tab appeared described a task that no
    // longer exists; forgetting it leaves the restored tab in the same feedback state as one that never had a binding.
    if (target.recovered === undefined || target.navigated || !answered || catalogRecord !== undefined) return;
    const bindings = taskBindings, session = sessionId, layout = { id: tabId, kind: tabKind, contentId: tabContentId };
    untrack(() => { bindings.forget(session, layout); });
  });
  // A ready catalog from a read this tab may not use is not the answer: the tab is waiting for its own read.
  const pending = $derived(catalog.status === 'ready' && !answered);
</script>
{#if task === undefined}<div class={css.tabBody}>{#if answered}<div class={css.empty} role="status"><IconClockOutlineRegular size={24} className={css.emptyGlyph} /><h3>{t('detail.missing')}</h3></div>{:else}<CatalogFeedback status={pending ? 'loading' : catalog.status} populated={false} {onRetry} {t} />{/if}</div>{:else}<div class={css.tabBody}><TaskDetail {...detail.props} {task} authoritative={catalogRecord !== undefined} onDeleted={() => { tab.actions.close(); }} /></div>{/if}
