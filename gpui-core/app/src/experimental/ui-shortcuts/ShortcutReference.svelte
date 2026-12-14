<!-- Port of ShortcutReference (packages/client/ui-shortcuts/src/client/Reference.tsx): the single searchable, editable
     reference dialog. Core actions in product order, then other commands by ID within each group; search relevance
     takes precedence. -->
<script>
  import { primaryClick } from '../../primitives/control-dom.js';
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Modal from '../../primitives/Modal.svelte';
  import ShortcutKeys from '../../primitives/ShortcutKeys.svelte';
  import Toast from '../../primitives/Toast.svelte';
  import { isBehindModal } from '../../primitives/modal-layer.ts';
  import { focusWithoutRing } from '../../ported/packages/client/ui-primitives/src/client/focus.ts';
  import { IconCloseOutlineRegular, IconRefreshOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { TextSearchIndex } from '../../TextSearchIndex.ts';
  import { shortcutFailure, shortcutReadFailure } from '../../client-modules/packages/client/ui-shortcuts/src/client/feedback.js';
  import css from '../../ported/packages/client/ui-shortcuts/src/client/Reference.module.css';
  import { controlled, valueAttribute } from '../ui-schedule/controlled.js';
  import ShortcutEditor from './ShortcutEditor.svelte';
  import ShortcutIcon from './ShortcutIcon.svelte';

  /** Core reference positions are independent of labels and plugin registration order. */
  const coreActionOrder = new Map([
    'shortcuts.open', 'session.new', 'sidebar.left.toggle', 'session.search', 'workspace.add', 'session.rename',
    'session.fork', 'session.archive', 'settings.open', 'fontSize.increase', 'fontSize.decrease', 'workspace.openLocal',
    'sidebar.right.toggle', 'workspace.files', 'browser.new', 'terminal.new', 'pane.split', 'pane.fullscreen.toggle',
    'page.refresh', 'page.close',
  ].map((id, index) => [id, index]));

  let props = $props();
  const storeState = $derived(props.useStore(state => state));
  const open = $derived(storeState.open);
  const query = $derived(storeState.query);
  const focusRequest = $derived(storeState.focusRequest);
  const catalog = $derived(props.useCatalog(value => value));
  const config = $derived(props.useConfig(value => value));
  const fixedCatalog = $derived(props.useFixedCatalog(value => value));
  const runtime = $derived(props.runtime);
  const t = $derived(props.t);
  let target = $state.raw(null);
  let resetRevision = $state.raw(null);
  let busy = $state(false);
  let toast = $state.raw(null);
  let search = $state(null);
  let mounted = true;
  $effect(() => () => { mounted = false; });
  const dismissToast = () => { toast = null; };
  function notify(text, error = false) {
    const previous = toast;
    if (error && previous?.error && previous.text === text) return;
    toast = { text, error, seq: (previous?.seq ?? 0) + 1 };
  }
  $effect(() => {
    if (open && config.status === 'unreadable') {
      const text = shortcutReadFailure(config, runtime, t);
      untrack(() => { notify(text, true); });
    }
  });
  function closeEditor() {
    target = null;
    const dialog = search?.closest('[role="dialog"]');
    if (dialog != null) focusWithoutRing(dialog, { preventScroll: true });
  }
  function closeReference() {
    if (busy) return;
    if (resetRevision !== null) resetRevision = null;
    else if (target !== null) closeEditor();
    else props.actions.close();
  }
  $effect(() => { if (!open) untrack(() => { resetRevision = null; }); });
  async function persist(...args) {
    busy = true;
    const result = await props.edit(...args);
    if (mounted) busy = false;
    return result;
  }
  async function resetAll() {
    if (resetRevision === null) return;
    const result = await persist({ type: 'reset-all' }, resetRevision);
    if (!mounted) return;
    if (result.status === 'saved' || result.status === 'stale') resetRevision = null;
    notify(result.status === 'saved' ? t('reset-saved')
      : result.status === 'write-failed' ? t('reset-failed') : shortcutFailure(result, catalog, t, runtime), result.status !== 'saved');
  }
  // After the dialog (and its layer) mounted, as the original's layout effect on [open, focusRequest].
  $effect(() => {
    void focusRequest;
    if (!open) return;
    untrack(() => { if (search !== null && !isBehindModal(search)) focusWithoutRing(search); });
  });
  // Stop stays after the other fixed input actions.
  const entryIndex = $derived(new TextSearchIndex([
    ...catalog.map(row => ({
      ...row,
      names: [...row.aliases, row.keys.filter(key => key !== '+').join('+'), row.keys.filter(key => key !== '+').join(''), row.aria ?? '', row.aria?.replace('Meta', 'Cmd') ?? ''],
      group: 'application',
    })),
    ...fixedCatalog.map(row => ({ ...row, names: [row.id, row.keys.join(' ')] })),
  ].sort((left, right) => Number(left.id === 'response.stop') - Number(right.id === 'response.stop')
    || (coreActionOrder.get(left.id) ?? coreActionOrder.size) - (coreActionOrder.get(right.id) ?? coreActionOrder.size)
    || Number(left.id > right.id) - Number(left.id < right.id)), row => ({ fuzzy: [row.label, ...row.names] })));
  const matches = $derived(entryIndex.search(query));
  const modifiedCount = $derived(Object.keys(config.document.profiles[`${runtime}:${props.platform}`] ?? {}).length);
  $effect(() => {
    if (open && resetRevision === null && modifiedCount === 0) untrack(() => {
      if (document.activeElement === document.body && search !== null) focusWithoutRing(search);
    });
  });
  function onContentsPointerDown(event) {
    // A text target has no `closest`, so it keeps the editor open like a control does.
    if (target === null || busy
      || event.target.closest?.('button, input, a, [contenteditable="true"], [role="group"]') !== null) return;
    event.preventDefault();
    closeEditor();
  }
</script>

{#snippet contents()}<div class={css.contents} onpointerdowncapture={onContentsPointerDown}><header class={css.header}><h2 class={css.title}>{t('title')}</h2><button type="button" class={css.close} aria-label={t('close')} disabled={busy} onclick={primaryClick(closeReference)}><IconCloseOutlineRegular size={14} /></button></header><div class={css.searchRow}><div class={css.searchField} role="search" aria-label={t('search')}><svg class={css.searchIcon} width="14" height="14" viewBox="0 0 14 14" fill="none" aria-hidden="true"><path d="M10.28 5.86536C10.28 3.41381 8.29245 1.42644 5.84094 1.42627C3.38929 1.42627 1.40186 3.4137 1.40186 5.86536C1.40203 8.31686 3.38939 10.3044 5.84094 10.3044C8.29234 10.3043 10.2799 8.31676 10.28 5.86536ZM11.4174 5.86536C11.4172 8.94498 8.92057 11.4416 5.84094 11.4418C2.76117 11.4418 0.263843 8.94509 0.263672 5.86536C0.263672 2.78548 2.76106 0.288086 5.84094 0.288086C8.92067 0.288258 11.4174 2.78559 11.4174 5.86536Z" fill="currentColor" /><path d="M13.7372 12.9078L12.9323 13.7127L9.9732 10.7536L10.7781 9.94867L13.7372 12.9078Z" fill="currentColor" /></svg><input bind:this={search} data-modal-autofocus class={css.search} type="search" aria-label={t('search')} placeholder={t('search')} value={query} {@attach valueAttribute(() => query)} {@attach controlled(() => query, (event) => { props.actions.search(event.target.value); })} />{#if query !== ''}<button type="button" class={css.clearSearch} aria-label={t('clear-search')} onclick={primaryClick(() => { props.actions.search(''); search?.focus(); })}><IconCloseOutlineRegular size={10} /></button>{/if}</div></div><div class={css.list} aria-busy={config.status === 'loading'}>{#each ['application', 'input', 'menus', 'approval'] as group (group)}{@const rows = matches.filter(row => row.group === group)}{#if rows.length > 0}<section aria-label={t(group)}>{#if group !== 'application'}<h3 class={css.group}>{t(group)}</h3>{/if}<ul class={css.rows}>{#each rows as row (row.id)}<li class={css.row}>{#if 'modified' in row && target?.id !== row.id}<button type="button" class={css.rowButton} aria-label={t('edit-label', { command: row.label })} disabled={busy || config.status !== 'ready'} onclick={primaryClick(() => { target = row; })}></button>{/if}<span class={css.commandLabel}>{row.label}</span><span class={css.binding}>{#if 'modified' in row}{#if target?.id === row.id}{#key row.id}<ShortcutEditor target={row} useCatalog={props.useCatalog} useConfig={props.useConfig} useFixedCatalog={props.useFixedCatalog} platform={props.platform} runtime={props.runtime} edit={persist} recording={props.recording} describeBinding={props.describeBinding} {t} onClose={closeEditor} onSaved={() => { notify(t('saved')); closeEditor(); }} onError={(message) => { notify(message, true); }} />{/key}{:else}<span class={css.rowActions}><ShortcutIcon kind="edit" /></span>{#if row.keys.length === 0}<span class={css.unbound}>{t('unbound')}</span>{:else}<ShortcutKeys keys={row.keys} className={css.keyBadge} />{/if}{/if}{:else}<ShortcutKeys keys={row.keys} className={css.fixedKeyBadge} />{/if}</span></li>{/each}</ul></section>{/if}{/each}{#if matches.length === 0}<p class={css.hint} role="status">{t('empty')}</p>{/if}</div><footer class={css.footer}><button type="button" class={css.resetAll} disabled={busy || config.status !== 'ready' || modifiedCount === 0} onclick={primaryClick((event) => { event.currentTarget.focus(); target = null; resetRevision = config.revision; })}><IconRefreshOutlineRegular size={12} />{t('reset-all')}</button>{#if modifiedCount > 0}<span class={css.modifiedCount}>{t('modified-count', { count: modifiedCount })}</span>{/if}</footer></div>{/snippet}
{#snippet confirmFooter()}<Button data-modal-autofocus disabled={busy} onClick={() => { resetRevision = null; }}>{t('cancel')}</Button><Button variant="primary" disabled={busy || config.status !== 'ready'} onClick={() => { void resetAll(); }}>{t('reset')}</Button>{/snippet}
{#snippet toastIcon()}<ShortcutIcon kind={toast.error ? 'error' : 'success'} className={toast.error ? css.toastError : css.toastSuccess} />{/snippet}
<Modal {open} onClose={closeReference} title={t('title')} headless shortcutModal="shortcuts" className={css.dialog} children={contents} /><Modal open={open && resetRevision !== null} title={t('reset-title')} description={t('reset-description')} closeLabel={t('close-confirmation')} onClose={() => { if (!busy) resetRevision = null; }} footer={confirmFooter} />{#if toast !== null}{#key toast.seq}<Toast text={toast.text} onDone={dismissToast} icon={toastIcon} />{/key}{/if}
