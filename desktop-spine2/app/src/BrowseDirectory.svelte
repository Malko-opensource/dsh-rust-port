<script>
  import { onMount, tick } from 'svelte';
  import Button from './primitives/Button.svelte';
  import Input from './primitives/Input.svelte';
  import Modal from './primitives/Modal.svelte';
  import { browseDirectory, createBrowseDirectory } from './desktop.js';
  import dictionary from './browse-directory-locales.js';
  import { visibleEntries } from './browse-directory-entries.js';
  import * as common from './ported/packages/client/locale/src/locales/index.ts';

  let { onPicked, onCancel } = $props();
  const language = (typeof document === 'undefined' ? [] : [document.documentElement.lang, ...(navigator.languages ?? []), navigator.language])
    .filter(Boolean)
    .map(tag => tag.split('-')[0].toLowerCase()).find(tag => Object.hasOwn(common, tag)) ?? 'en';
  const base = common[language];
  const words = { ...dictionary.en, ...dictionary[language] };
  const title = words['browser.title'];
  const pathId = $props.id();
  const nameId = pathId + '-folder-name';
  let input = $state();
  let path = $state('');
  let listing = $state(null);
  let preview = $state(null);
  let error = $state('');
  let pending = $state(false);
  let folderName = $state(null);
  let createError = $state('');
  let creating = $state(false);
  let selected = $state(null);
  let showHidden = $state(false);
  const createParent = $derived(selected?.path ?? listing?.path);
  let alive = true;

  async function load(target, created = null) {
    if (pending || !alive) return;
    pending = true;
    error = '';
    try {
      const next = await browseDirectory(target);
      if (!alive) return;
      listing = next;
      path = next.path;
      selected = created;
      preview = null;
    } catch (reason) {
      if (alive) error = reason instanceof Error ? reason.message : String(reason);
    } finally {
      if (alive) {
        pending = false;
        await tick();
        if (alive && document.activeElement === document.body) input?.focus();
      }
    }
  }

  onMount(() => {
    void load('');
    return () => { alive = false; };
  });

  async function select(folder, level = listing) {
    if (!alive || pending) return;
    listing = level;
    path = level.path;
    selected = folder;
    preview = null;
    pending = true;
    error = '';
    try {
      const child = await browseDirectory(folder.path);
      if (alive) preview = child;
    } catch (reason) {
      if (alive) {
        selected = null;
        error = reason instanceof Error ? reason.message : String(reason);
      }
    } finally {
      if (alive) pending = false;
    }
  }

  function finish(selected) {
    if (!alive || folderName !== null) return;
    alive = false;
    if (selected === null) onCancel();
    else onPicked(selected);
  }

  function openCreate() {
    createError = '';
    folderName = '';
  }

  function closeCreate() {
    if (!creating) folderName = null;
  }

  async function confirmCreate(event) {
    event.preventDefault();
    if (!alive || creating || !folderName?.trim()) return;
    creating = true;
    createError = '';
    const parent = createParent;
    try {
      const createdPath = await createBrowseDirectory(parent, folderName);
      if (!alive) return;
      const created = { path: createdPath, name: folderName };
      folderName = null;
      selected = created;
      await load(parent, created);
    } catch (reason) {
      if (alive) createError = reason instanceof Error ? reason.message : String(reason);
    } finally {
      if (alive) creating = false;
    }
  }
</script>

<Modal open={true} onClose={() => finish(null)} {title} closeLabel={base.close}>
  <form onsubmit={event => { event.preventDefault(); void load(path); }}>
    <label for={pathId}>{words['browser.editPath']}</label>
    <div class="path">
      <Input id={pathId} value={path} readonly={pending} bind:element={input}
        oninput={event => path = event.currentTarget.value} />
      <Button type="submit" variant="outline" disabled={pending || !path}>{words['browser.open']}</Button>
    </div>
  </form>
  {#if pending}<p role="status">{words['browser.loading']}</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if listing}
    <label><input type="checkbox" bind:checked={showHidden} /> {words['browser.showHidden']}</label>
    <div class="levels" aria-busy={pending}>
      <ul aria-label={listing.path}>
        {#if listing.parent !== null}
          <li><Button aria-disabled={pending} onclick={() => load(listing.parent)}>Parent folder</Button></li>
        {/if}
        {#each visibleEntries(listing.folders, selected?.path ?? null, showHidden, null) as folder (folder.path)}
          <li><Button aria-current={selected?.path === folder.path ? 'true' : undefined}
            aria-disabled={pending} onclick={() => select(folder)}>{folder.name}</Button></li>
        {/each}
      </ul>
      {#if preview}
        <ul aria-label={preview.path}>
          {#each visibleEntries(preview.folders, null, showHidden, null) as folder (folder.path)}
            <li><Button aria-disabled={pending} onclick={() => select(folder, preview)}>{folder.name}</Button></li>
          {/each}
        </ul>
      {/if}
    </div>
    {#if listing.truncated || preview?.truncated}<p role="status">{words['browser.truncated']}</p>{/if}
  {/if}
  {#if selected}<p role="status">Selected folder <bdi>{selected.name}</bdi></p>{/if}
  {#snippet footer()}
    <Button variant="outline" disabled={pending || listing === null || listing.path !== path}
      onclick={openCreate}>{words['browser.newFolder']}</Button>
    <Button variant="outline" onclick={() => finish(null)}>{words['browser.cancel']}</Button>
    <Button variant="primary" disabled={pending || listing === null || listing.path !== path}
      onclick={() => finish(selected?.path ?? listing.path)}>Select folder</Button>
  {/snippet}
</Modal>

{#if folderName !== null}
  <Modal open={true} onClose={closeCreate} title={words['browser.newFolder']} closeLabel={base.close}
    description={createParent}>
    <form id={nameId + '-form'} onsubmit={confirmCreate} aria-busy={creating}>
      <label for={nameId}>{words['browser.folderName']}</label>
      <Input id={nameId} value={folderName} readonly={creating} data-modal-autofocus
        oninput={event => folderName = event.currentTarget.value} />
      {#if createError}<p role="alert">{createError}</p>{/if}
    </form>
    {#snippet footer()}
      <Button variant="outline" disabled={creating} onclick={closeCreate}>{words['browser.cancel']}</Button>
      <Button variant="primary" type="submit" form={nameId + '-form'}
        disabled={creating || !folderName?.trim()}>{creating ? base.submitting : words['browser.create']}</Button>
    {/snippet}
  </Modal>
{/if}

<style>
  form { display: grid; gap: .35rem; }
  .path { display: flex; align-items: stretch; gap: .5rem; }
  .path > :global(span) { flex: 1; min-width: 0; }
  .levels { display: flex; gap: .5rem; }
  .levels > ul { flex: 1; min-width: 0; }
  ul { list-style: none; margin: .75rem 0 0; padding: 0; max-height: min(45vh, 20rem); overflow-y: auto; }
  li { overflow-wrap: anywhere; }
</style>
