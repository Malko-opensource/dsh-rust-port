<script>
  import { WorkspaceSessionProjections } from './workspace-session-projections.js';
  import {selectSessionDirectory} from './client-modules/packages/api/session-controller/src/client/sessions/directories.js';
  import SessionTranscript from './SessionTranscript.svelte';
  import {MarqueeText} from './primitives/marquee.js';
  import MarqueeRow from './primitives/MarqueeRow.svelte';
  import { PinnedIndicator } from './projected-ui/packages/client/ui-workspace/src/client/rows/Rows/mounted.js';
  import { onDestroy, onMount } from 'svelte';
  import { createDraftPool } from './composer/draft-pool.js';
  import { listWorkspaceSessions, setSessionPin } from './desktop.js';

  import { accountOrders, orderSource } from './workspace-order.js';
  import { pinOrderAccounts } from './ported/packages/client/ui-workspace/src/client/pin-order.js';
  import { sectionMembers, sessionTitle, sessionVisible } from './ported/packages/client/ui-workspace/src/client/tree-order.js';
  import { sessionDragOrder } from './ported/packages/client/ui-workspace/src/client/rows/session-drag.js';
  import { SESSION_DRAG_TYPE, rowHalf, DRAG_PREVIEW_PROPERTIES } from './ported/packages/client/ui-workspace/src/client/rows/row-drag.js';
  import { createRowDragPreview } from './ported/packages/client/ui-primitives/src/client/row-drag-preview.js';
  import rowStyles from './ported/packages/client/ui-workspace/src/client/rows/Rows.module.css';

  let { useContextMenu, commandContext, workspaceId, workspaceModel, workspaceView, sidebar, words, base, language, registry } = $props();
  const drafts = createDraftPool({
    uploads: () => commandContext?.get('fileUpload'),
    prompt: (request, signal) => commandContext.get('remote').session.prompt(request,signal),
    cancel: request => commandContext.get('remote').session.cancel(request),
  });
  onDestroy(() => drafts.dispose());
  const rowTranslate = $derived.by(() => { const labels = words; return key => labels[key]; });
  const projectionValues = new WorkspaceSessionProjections();
  let sessionRows = $state.raw(null);
  const snapshot = $derived(sessionRows && registry?.phase === 'ready'
    ? {...sessionRows, pinnedSessionIds: registry.pinnedSessionIds, archivedSessionIds: registry.archivedSessionIds}
    : sessionRows);
  let view = $state.raw(null);
  let opened = $state(null);
  let observed = $state.raw();
  const sessionList = $derived({byId:Object.fromEntries((sessionRows?.items ?? []).map(row=>[row.sessionId,row])), projectionsBySession:{}});
  function observeHistory(id, lease, open) {
    if (open) observed = {id,lease};
    else if (observed?.lease === lease) observed = undefined;
  }
  let pending = $state(true);
  let error = $state('');
  let drag = $state(null);
  let mounted = false;
  $effect(() => {
    if (sidebar) sidebar.select(opened?.id, observed && observed.id===opened?.id ? sessionList : undefined);
  });
  const previews = new WeakMap();
  const filter = $derived(view?.archivedFilter ?? 'default');
  const source = $derived(snapshot && orderSource(snapshot, opened?.id));
  const orders = $derived(source && view && accountOrders(source, view));
  const rows = $derived.by(() => {
    if (!orders) return [];
    const pinned = new Set(snapshot.pinnedSessionIds);
    const archived = new Set(snapshot.archivedSessionIds);
    const items = new Map(snapshot.items.map(row => [row.sessionId, row]));
    const visible = (orders[workspaceId] ?? []).flatMap(id => {
      const row = items.get(id);
      if (!row || !sessionVisible(source.summaries[id], opened?.id, archived, filter)) return [];
      return [{ id, blank: row.blank, title: sessionTitle({blank: row.blank, title: row.projectionValues.title}) || words['session.untitled'],
        archived: archived.has(id), pinned: pinned.has(id) && !archived.has(id) }];
    });
    return sectionMembers(visible, pinned, archived);
  });

  function sessionDirectory(id) {
    return selectSessionDirectory(sessionList, id);
  }

  function acceptOpening(id, baseline) {
    if (mounted && opened?.id === id) sessionRows = projectionValues.acceptOpening(id, baseline);
  }

  function ownPreview(element, sessionId) {
    const resource = createRowDragPreview(rowStyles.dragPreview, DRAG_PREVIEW_PROPERTIES);
    previews.set(element, resource.value);
    return { destroy() {
      resource.dispose();
      previews.delete(element);
      if (drag?.sessionId === sessionId) drag = null;
    } };
  }
  function start(event, row) {
    if (pending || row.blank || row.archived || !event.dataTransfer) { event.preventDefault(); return; }
    // The native local main window owns this profile's workspace accounts.
    event.dataTransfer.effectAllowed = 'copyMove';
    event.dataTransfer.setData(SESSION_DRAG_TYPE, row.id);
    event.dataTransfer.setData('text/plain', row.id);
    drag = {sessionId: row.id, pinned: row.pinned, over: null};
    previews.get(event.currentTarget).start(event);
  }
  function hover(event, row) {
    if (!drag || drag.pinned !== row.pinned) return;
    event.preventDefault();
    event.dataTransfer.dropEffect = 'move';
    drag.over = {id: row.id, half: row.blank ? 'after' : rowHalf(event)};
  }
  function commit(over) {
    const active = drag;
    drag = null;
    if (!active || !over || pending) return;
    const next = sessionDragOrder(orders[workspaceId], rows, active, over);
    if (next) workspaceView.actions.setSessionOrder(workspaceId, next, orders);
  }
  function drop(event, row) {
    if (!drag || drag.pinned !== row.pinned) return;
    event.preventDefault();
    commit({id: row.id, half: row.blank ? 'after' : rowHalf(event)});
  }
  function documentOver(event) {
    if (drag) { event.preventDefault(); event.dataTransfer.dropEffect = 'move'; }
  }
  function end(event) {
    if (previews.get(event.currentTarget)?.clear()) commit(event.dataTransfer?.dropEffect === 'copy' ? null : drag?.over);
  }
  async function pin(row) {
    await refresh(async () => {
      if (!workspaceModel) return setSessionPin(row.id, !row.pinned);
      const result = row.pinned ? await workspaceModel.unpinSession(row.id) : await workspaceModel.pinSession(row.id);
      if (!result.ok) throw result.error;
    }, next => {
      if (!row.pinned) workspaceView.actions.pinSessionOrder(row.id, pinOrderAccounts(next.workspaces, row.id), orderSource(next, opened?.id));
    });
  }
  async function createSession() {
    let id;
    await refresh(async () => {
      const result = await commandContext.get('remote').session.create({workspaceId});
      if (!result.ok) throw result.error;
      id = result.value.sessionId;
    }, () => {
      if (id) opened = {id,title:words['session.untitled']};
    });
  }
  async function refresh(operation, afterRead) {
    pending = true;
    error = '';
    try {
      if (operation) await operation();
      if (!mounted) return;
      const next = await listWorkspaceSessions(workspaceId);
      if (mounted) {
        sessionRows = projectionValues.acceptList(next);
        workspaceView.actions.retainAccountKeys(Object.keys(orderSource(sessionRows, opened?.id).members));
        afterRead?.(sessionRows);
      }
    } catch (reason) {
      if (mounted) error = String(reason);
    } finally {
      if (mounted) pending = false;
    }
  }

  $effect(() => {
    const model = workspaceView;
    const sync = () => { view = model.getSnapshot(); };
    sync();
    return model.subscribe(sync);
  });
  onMount(() => {
    mounted = true;
    refresh();
    return () => { mounted = false; sidebar?.select(undefined); };
  });
</script>

<svelte:document ondragover={documentOver} ondrop={event => { if (drag) event.preventDefault(); }}/>
<section aria-label={words['section.sessions']} aria-busy={pending}>
  <h2>{words['section.sessions']}</h2>
  {#if commandContext?.get('remote')?.session}
    <button type="button" disabled={pending} onclick={() => void createSession()}>{words['actions.newSession']}</button>
  {/if}
  <label>
    {words['filterBy.label']}
    <select value={filter} onchange={event => workspaceView.actions.setArchivedFilter(event.currentTarget.value)}>
      <option value="default">{words['viewOptions.hideArchived']}</option>
      <option value="show">{words['viewOptions.showArchived']}</option>
      <option value="only">{words['viewOptions.onlyArchived']}</option>
    </select>
  </label>
  <label>
    {words['orderBy.label']}
    <select value={view?.orderBy ?? 'updated'} disabled={pending || !orders} onchange={event => workspaceView.actions.setOrderBy(event.currentTarget.value, orders)}>
      <option value="manual">{words['orderBy.manual']}</option>
      <option value="updated">{words['orderBy.updated']}</option>
    </select>
  </label>
  {#if error}
    <p role="alert">{error} <button onclick={() => refresh()}>{base.retry}</button></p>
  {/if}
  {#if rows.length}
    <ul>
      {#each rows as row (row.id)}
        <MarqueeRow>
          {#snippet children(ref,pointer)}
            <li {...pointer} use:ownPreview={row.id} data-row-key={'session:' + row.id} draggable={!pending && !row.archived && !row.blank}
              class={[rowStyles.sessionRow, drag?.over?.id === row.id && (drag.over.half === 'before' ? rowStyles.dropBefore : rowStyles.dropAfter)]}
              ondragstart={event => start(event, row)} ondragover={event => hover(event, row)}
              ondrop={event => drop(event, row)} ondragend={end}>
              {#snippet titleText()}<MarqueeText {ref} className={rowStyles.title}>{row.title}</MarqueeText>{/snippet}
              {#if row.archived}{@render titleText()}
              {:else}<button class="title" onclick={() => opened = row}>{@render titleText()}</button>{/if}
              {#if !row.blank && row.pinned && !row.archived}
                <span class={rowStyles.rowResting}><PinnedIndicator t={rowTranslate}/></span>
              {/if}
              {#if row.archived}
                <small>{words['row.archived']}</small>
              {:else}
                <button disabled={pending} onclick={() => pin(row)}>
                  {words[row.pinned ? 'menu.unpinSession' : 'menu.pinSession']}
                </button>
              {/if}
            </li>
          {/snippet}
        </MarqueeRow>
      {/each}
    </ul>
  {:else if !pending && !error}
    <p>{words[filter === 'only' ? 'empty.noneArchived' : 'empty.none']}</p>
  {/if}
</section>
{#if opened}
  {#key opened.id}<SessionTranscript {useContextMenu} {commandContext} {workspaceId} sessionId={opened.id} directory={sessionDirectory(opened.id)} title={rows.find(row => row.id === opened.id)?.title ?? opened.title}
    {language} {base} draft={drafts.forSession(opened.id)} onProjections={acceptOpening} onHistoryLease={observeHistory} onClose={() => opened = null}/>{/key}
{/if}

<style>
  select, button { font: inherit; }
  ul { list-style: none; padding: 0; }
  li { display: flex; gap: .75rem; align-items: baseline; padding-block: .35rem; }
  li span, .title { flex: 1; overflow-wrap: anywhere; }
  .title { text-align: start; min-width: 0; }
</style>
