<!-- Port of WorkspacePickFlow (packages/client/ui-workspace/src/client/WorkspacePicker.tsx:30-262): the reusable
     pick/add core — the Workspace menu, the composed directory-flow hole and the adoption error dialog. The
     `workspace.picker` Factory (WorkspacePickerFactory.svelte) wraps it under its own hole; the desktop root page
     (WorkspacePicker.svelte) uses it add-only for its "Add workspace" button, as the original WorkspaceBrowser does
     (rows/WorkspaceBrowser.tsx:1326-1342). `renderDirectoryFlow` is a snippet taking the owner conversation
     (React: a function returning the hole's element). -->
<script>
  import { untrack } from 'svelte';
  import Menu from '../primitives/Menu.svelte';
  import Modal from '../primitives/Modal.svelte';
  import Button from '../primitives/Button.svelte';
  import { IconFolderCloseRegular, IconPlusOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-workspace/src/client/WorkspacePicker.module.css';
  import { distinguishingPathSuffixes } from '../ported/packages/client/ui-workspace/src/client/path-suffix.ts';
  import { workspaceDisplayTitle } from '../../../upstream/default-workspace.ts';
  import { TextSearchIndex } from '../TextSearchIndex.ts';

  const ADD_WORKSPACE = '::add-workspace';
  const VISIBLE_WORKSPACE_ROWS = 6;

  let {
    t, open, anchorRef, useWorkspaces, createWorkspace, useDirectoryFlow, renderDirectoryFlow, onPick, onClose,
    addOnly = false, onBusyChange, side = 'bottom', selectedId,
  } = $props();

  // Without an owner-provided anchor, the menu remains hidden.
  const absentAnchor = { current: null };
  const workspaceSnapshot = $derived(useWorkspaces(state => state));
  const workspaces = $derived(workspaceSnapshot.items);
  const showSearch = $derived(!addOnly && workspaces.length > 1);
  let storedQuery = $state('');
  // React resets the query during render whenever the menu closes or loses its search: the reset is visible in the
  // same render, so the effective query reads '' right away and the stored one is cleared before the DOM updates.
  const query = $derived(open && showSearch ? storedQuery : '');
  $effect.pre(() => {
    if ((!open || !showSearch) && untrack(() => storedQuery) !== '') storedQuery = '';
  });
  let errorOpen = $state(false);
  let modalError = $state(null);
  let flowOpen = $state(false);
  let pickingFolder = $state(false);
  // One picking interaction at a time: while the flow is open or its pick is being adopted, every other menu action
  // stays disabled.
  const flowBusy = $derived(flowOpen || pickingFolder);
  $effect(() => { const busy = flowBusy, report = onBusyChange; untrack(() => report?.(busy)); });

  // The occupied hole gates the picking affordance; the bound hook keeps occupancy live.
  const flowAvailable = $derived(useDirectoryFlow(occupied => occupied));
  // An occupant that unloads mid-interaction leaves nobody to cancel: an open flow over an empty hole withdraws.
  $effect(() => {
    if (flowOpen && !flowAvailable) flowOpen = false;
  });
  const addEntries = $derived(flowAvailable
    ? [{ id: ADD_WORKSPACE, label: t('menu.addWorkspace'), icon: plusIcon, disabled: flowBusy }]
    : []);
  // With workspaces listed, the add action pins below the scroll region; otherwise it IS the menu.
  const pinAdd = $derived(!addOnly && workspaces.length > 0);
  const defaultWorkspaceName = $derived(t('workspace.defaultName'));
  const listed = $derived.by(() => {
    if (!pinAdd) return [];
    const rows = workspaces.map(workspace => ({
      id: workspace.workspaceId,
      title: workspaceDisplayTitle(workspace.title, defaultWorkspaceName),
      path: workspace.path,
    }));
    const suffixes = distinguishingPathSuffixes(rows);
    return rows.map(row => ({ ...row, suffix: suffixes.get(row.id) }));
  });
  const searchIndex = $derived(open && showSearch
    ? new TextSearchIndex(listed, ({ title, path }) => ({ fuzzy: [title], substring: [path] }))
    : undefined);
  const matching = $derived(searchIndex?.search(query) ?? listed);
  const items = $derived(pinAdd
    ? matching.map(row => ({
      id: row.id,
      // The title gives way first, so the suffix that tells the rows apart stays visible; the native tooltip carries
      // the full path.
      label: row.suffix === undefined ? row.title : (anchor) => disambiguated(anchor, () => row),
      icon: folderIcon,
      disabled: flowBusy,
    }))
    : addEntries);
  // Nothing listed and nothing to add with: the anchor gesture shows nothing at all.
  const menuIsEmpty = $derived(!pinAdd && addEntries.length === 0);

  const closeModal = () => {
    errorOpen = false;
    modalError = null;
  };

  /** Adopt a picked directory; failures land in the folder-error dialog (Choose again reopens the flow). */
  const adoptDirectory = path => createWorkspace({ path }).then((workspace) => {
    flowOpen = false;
    onPick(workspace.workspaceId);
  }).catch((reason) => {
    modalError = reason instanceof Error ? reason.message : String(reason);
    flowOpen = false;
    errorOpen = true;
  });

  const openDirectoryFlow = () => {
    onClose();
    errorOpen = false;
    modalError = null;
    flowOpen = true;
  };

  // With no workspaces listed and the add action the only entry left, the anchor gesture IS that action. An empty
  // list is only final once the baseline lands; the add-only surface lists nothing and never waits.
  const listSettled = $derived(addOnly || workspaceSnapshot.phase === 'ready');
  const addIsTheOnlyEntry = $derived(!pinAdd && listSettled && addEntries.length === 1);
  // `flowBusy` gates this exactly as it disables the equivalent menu entry.
  $effect(() => {
    if (open && addIsTheOnlyEntry && !flowBusy) untrack(openDirectoryFlow);
  });

  /** Owner side of the flow conversation: adopt keeps the flow open (busy) until the Host answers. */
  const flowOwner = $derived({
    open: flowOpen,
    busy: pickingFolder,
    onPicked: (path) => {
      pickingFolder = true;
      void adoptDirectory(path).finally(() => { pickingFolder = false; });
    },
    onCancel: () => { flowOpen = false; },
    onError: (message) => {
      flowOpen = false;
      modalError = message;
      errorOpen = true;
    },
  });

  const handleSelect = (id) => {
    if (id === ADD_WORKSPACE) {
      openDirectoryFlow();
      return;
    }
    onPick(id);
  };
  const menuOpen = $derived(open && !addIsTheOnlyEntry && !menuIsEmpty);
</script>

{#snippet plusIcon()}<IconPlusOutlineRegular size={16} />{/snippet}
{#snippet folderIcon()}<IconFolderCloseRegular size={16} />{/snippet}
{#snippet disambiguated(row)}<span class={css.disambiguated} title={row.path}><span class={css.title}>{row.title}</span>{' '}<span class={css.pathSuffix}>{row.suffix}</span></span>{/snippet}
{#snippet modalFooter()}<Button variant="outline" className={css.modalAction} onClick={closeModal}>{t('cancel')}</Button><Button variant="primary" className={css.modalAction} disabled={!flowAvailable} onClick={openDirectoryFlow}>{t('folderError.retry')}</Button>{/snippet}
{#snippet modalBody()}<div class={css.modalError} role="alert">{modalError}</div>{/snippet}
<Menu open={menuOpen} anchor={null} {items} footer={pinAdd ? addEntries : undefined}
  search={showSearch ? { label: t('picker.search'), value: query, onChange: (value) => { storedQuery = value; }, emptyMessage: t('picker.noResults'), skipAutoFocusOnTouch: true } : undefined}
  maxVisibleRows={pinAdd ? VISIBLE_WORKSPACE_ROWS : undefined} {selectedId} onSelect={handleSelect} {onClose} {side} portal
  anchorRef={anchorRef ?? absentAnchor} />{#if menuOpen && workspaceSnapshot.phase === 'pending'}<div class={css.menuStatus} role="status">{t('picker.loading')}</div>{/if}{@render renderDirectoryFlow(flowOwner)}<Modal open={errorOpen} onClose={closeModal} closeLabel={t('close')} title={t('folderError.title')} footer={modalFooter} children={modalBody} />
