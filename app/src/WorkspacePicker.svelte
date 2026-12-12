<script>
  import { registerWorkspaceAdd } from './workspace-add-shortcut.js';
  import {createSubscriber} from 'svelte/reactivity';
  import { onMount, onDestroy, untrack } from 'svelte';
  import { createWorkspaceViewStore } from './ported/packages/client/ui-workspace/src/client/stores.js';
  import { snapshot as readSidebar } from './sidebar-snapshot.js';
  import SidebarSurface from './SidebarSurface.svelte';
  import WorkspaceSessions from './WorkspaceSessions.svelte';
  import IconSprite from './IconSprite.svelte';
  import { IconFolderCloseRegular, IconPlusOutlineRegular } from './ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import Button from './primitives/Button.svelte';
  import css from './ported/packages/client/ui-workspace/src/client/WorkspacePicker.module.css';
  import ChildOutlet from './ChildOutlet.svelte';
  import ForwardSlot from './ForwardSlot.svelte';
  import PackagedDirectoryFlow from './DirectoryFlow.svelte';
  import WorkspacePickFlow from './workspace-picker/WorkspacePickFlow.svelte';
  import { WorkspaceCreateError } from './workspace-controller.js';
  import { pickDirectory } from './desktop.js';
  import { createWorkspaceList, followWorkspaceList } from './workspace-list.js';
  import { distinguishingPathSuffixes } from './ported/packages/client/ui-workspace/src/client/path-suffix.ts';
  import * as dictionaries from './ported/packages/client/ui-workspace/src/client/locales.ts';
  import * as common from './ported/packages/client/locale/src/locales/index.ts';
  import { workspaceDisplayTitle } from '../../upstream/default-workspace.ts';
  import { TextSearchIndex } from './TextSearchIndex.ts';

  let { fallbackSprite = true, onPick = () => {}, locale, useContextMenu, commandContext, sidebar:initialSidebar, sidebarSource, slotHost, renderSlot } = $props();
  const sidebar = $derived(sidebarSource ? readSidebar(sidebarSource) : initialSidebar);
  const browserLanguage = (typeof window === 'undefined' ? [] : [...(navigator.languages ?? []), navigator.language])
    .filter(Boolean).map(tag => tag.split('-')[0].toLowerCase()).find(tag => Object.hasOwn(common, tag)) ?? 'en';
  const language = $derived((locale ?? browserLanguage).split('-')[0]);
  const words = $derived(dictionaries[language] ?? dictionaries.en);
  const base = $derived(common[language] ?? common.en);
  const workspaceView = createWorkspaceViewStore().create();
  const model = untrack(() => commandContext?.get?.('workspaces')?.list) ?? createWorkspaceList();
  const workspaceSnapshot = $derived(readSidebar(model));
  const workspaces = $derived(workspaceSnapshot.items.map(item => ({ ...item, id: item.workspaceId })));
  let feed;
  let selectedId = $state(null);
  // The add request and the flow's busy report (original WorkspaceBrowser: wsPickerOpen / setDirectoryBusy).
  let open = $state(false);
  let flowBusy = $state(false);
  let loading = $state(true);
  let pending = $state(false);
  let query = $state('');
  let error = $state(null);
  let operation = $state(null);
  let title = $state('');
  let alive = true;
  const sidebarViews = $derived(readSidebar(sidebar?.views) ?? []);
  const selected = $derived(workspaces.find(item => item.id === selectedId));
  const label = title => workspaceDisplayTitle(title, base['workspace.defaultName']);
  const rows = $derived(workspaces.map(item => ({ ...item, title: label(item.title) })));
  const suffixes = $derived(distinguishingPathSuffixes(rows));
  const index = $derived(new TextSearchIndex(rows, ({ title, path }) => ({ fuzzy: [title], substring: [path] })));
  const matching = $derived(index.search(query));
  const busy = $derived(flowBusy || pending || loading);
  // The flow's locale seat: the workspace namespace, then the common vocabulary, then the key (as the product seat).
  const t = $derived(key => words[key] ?? base[key] ?? key);
  const useWorkspaces = select => select(workspaceSnapshot);
  const useDirectoryFlow = select => select(Boolean(DirectoryFlow));
  const createWorkspace = input => model.create(input).then(result => {
    if (!result.ok) throw new WorkspaceCreateError(result.error);
    return result.value.workspace;
  });

  onDestroy(() => { alive = false; feed?.dispose(); });
  const flowSlot = 'sidebar.workspaces.directoryFlow';
  const watchFlow = createSubscriber(update => commandContext?.slots.subscribe(flowSlot,update));
  const DirectoryFlow = $derived.by(() => {
    if (!commandContext) return PackagedDirectoryFlow;
    watchFlow();
    return commandContext.slots.entriesOfSlot(flowSlot)[0]?.component;
  });
  onMount(() => {
    void load();
    if (!commandContext) return;
    const fiber=commandContext.inject(['slots','locale','shortcuts'], ctx => {
      registerWorkspaceAdd(ctx,{
        state:{getSnapshot:()=>({directoryBusy:flowBusy || pending})},
        add:choose
      });
    });
    return () => { void fiber.dispose(); };
  });
  async function load() {
    loading = true;
    error = null;
    feed?.dispose();
    const next = followWorkspaceList(model, reason => {
      if (alive) error = {kind:'list', message:String(reason)};
    });
    feed = next;
    await next.ready;
    if (alive && feed === next) loading = false;
  }
  function choose() { operation = null; error = null; open = true; }
  function fail(reason, kind) { error = { message: String(reason), kind }; }
  function select(id) { selectedId = id; query = ''; onPick(id); }
  async function change(event) {
    event.preventDefault();
    if (busy || !selected || !operation) return;
    const id = selected.id;
    pending = true;
    try {
      const result = operation === 'rename' ? await model.rename(id, title) : await model.delete(id);
      if (!result.ok) throw result.error;
      if (alive && operation === 'delete') selectedId = null;
      if (alive) { operation = null; error = null; }
    } catch (reason) { if (alive) fail(reason, 'change'); }
    finally { if (alive) pending = false; }
  }
</script>

{#if fallbackSprite}<IconSprite/>{/if}
<section aria-labelledby="workspace-heading">
  <h1 id="workspace-heading">{words['section.workspaces']}</h1>
  <button onclick={choose} disabled={flowBusy || pending || !DirectoryFlow}><IconPlusOutlineRegular size={16}/> {words['menu.addWorkspace']}</button>
  {#if workspaces.length > 1}
    <input type="search" bind:value={query} aria-label={words['picker.search']} placeholder={words['picker.search']} disabled={busy}/>
  {/if}
  {#if matching.length}
    <ul>{#each matching as item (item.id)}
      <li><button aria-pressed={selectedId === item.id} title={item.path} disabled={busy}
          onclick={() => { operation = null; error = null; select(item.id); }}>
        <IconFolderCloseRegular size={16}/>
        {#if suffixes.has(item.id)}<span class={css.disambiguated}><span class={css.title}>{item.title}</span>
          <span class={css.pathSuffix}>{suffixes.get(item.id)}</span></span>{:else}{item.title}{/if}
      </button></li>
    {/each}</ul>
  {:else if query}<p>{words['picker.noResults']}</p>{/if}
  {#if selected}
    <p><strong>{label(selected.title)}</strong><br/><span>{selected.path}</span></p>
    {#if !operation}
      <button disabled={busy} onclick={() => { title = selected.title; operation = 'rename'; }}>{words.rename}</button>
      <button disabled={busy} onclick={() => operation = 'delete'}>{words['delete.workspace']}</button>
    {:else}
      <form onsubmit={change}>
        {#if operation === 'rename'}
          <label>{words['field.workspaceName']} <input bind:value={title} disabled={busy}/></label>
        {:else}<p>{words['delete.desc'].replace('{name}', label(selected.title))}</p>{/if}
        <button type="submit" disabled={busy}>{base.ok}</button>
        <button type="button" disabled={busy} onclick={() => { operation = null; error = null; }}>{base.cancel}</button>
      </form>
    {/if}
    {#key selected.id}<WorkspaceSessions {useContextMenu} {commandContext} workspaceModel={model} workspaceId={selected.id} registry={workspaceSnapshot} {sidebar} {workspaceView} {words} {base} {language}/>{/key}
  {/if}
  {#each sidebarViews as view (view.generation)}
    {@const record = sidebar.record(view.id)}
    {#if record}<SidebarSurface {record} selected={view.selected} {sidebar} {slotHost} {renderSlot} ctx={commandContext}/>{/if}
  {/each}
  {#if error}
    <div role="alert"><p>{error.message}</p>
      {#if error.kind === 'list'}<Button onclick={load}>{base.retry}</Button>
      {:else}<Button onclick={() => error = null}>{base.cancel}</Button>{/if}
    </div>
  {/if}
</section>
{#if renderSlot && slotHost}<ForwardSlot request={renderSlot('shell.overlay',{})} />{/if}
{#snippet directoryFlow(owner)}
  {#if renderSlot && slotHost}
    <ChildOutlet host={slotHost} slot={renderSlot(flowSlot,{...owner,pick:pickDirectory})}>
      {#snippet occupant(entry,flowOwner)}<entry.component {...flowOwner}/>{/snippet}
    </ChildOutlet>
  {:else if DirectoryFlow}
    <DirectoryFlow {...owner} pick={pickDirectory}/>
  {/if}
{/snippet}
<WorkspacePickFlow {t} {open} {useWorkspaces} {createWorkspace} {useDirectoryFlow} renderDirectoryFlow={directoryFlow} addOnly
  onBusyChange={value => { flowBusy = value; }} onPick={select} onClose={() => { open = false; }} />

<style>
  :global(body) { margin: 0; background: #f6f6f5; color: #202124; font: 15px system-ui, sans-serif; }
  section { max-width: 40rem; margin: 12vh auto; padding: 2rem; }
  h1 { font-size: 1.6rem; }
  button, input { font: inherit; padding: .55rem .9rem; border: 1px solid #bcc0c4; border-radius: .45rem; background: white; }
  ul { padding: 0; list-style: none; }
  li button { width: 100%; text-align: start; }
  [aria-pressed="true"] { border-color: currentColor; }
  p { overflow-wrap: anywhere; line-height: 1.6; }
  span { color: #515761; }
  [role="alert"] { margin-top: 1rem; }
</style>
