<!-- Port of packages/client/ui-schedule/src/client/TaskManagerPage.tsx: cross-session retained reminders with local
     search and selection, manual creation, inline editing, and authoritative deletion, beside the selected task's
     detail. -->
<script>
  import { untrack } from 'svelte';
  import clsx from 'clsx';
  import {
    IconChevronDownOutlineRegular, IconClockOutlineRegular, IconCloseOutlineRegular, IconEditOutlineRegular, IconEllipsisOutlineRegular,
    IconPlusOutlineRegular, IconSearchOutlineRegular, IconTrashOutlineRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { ReferenceIconRegular } from '../../projected-ui/packages/client/ui-primitives/src/client/ReferenceIcon/index.js';
  import Button from '../../primitives/Button.svelte';
  import Input from '../../primitives/Input.svelte';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import Modal from '../../primitives/Modal.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import ScheduleEmptyIllustration from '../../translated/port_scheduleemptyillustration_e47cf4b5edcb/ScheduleEmptyIllustration.svelte';
  import { TextSearchIndex } from '../../TextSearchIndex.ts';
  import { taskNextRunAt, taskSessionId } from '../../client-modules/packages/client/ui-schedule/src/client/task-record.js';
  import CatalogFeedback from './CatalogFeedback.svelte';
  import ScheduleRecommendations from './ScheduleRecommendations.svelte';
  import TaskDetail from './TaskDetail.svelte';
  import { createTaskDetail } from './task-detail.svelte.js';
  import { createRelativeClock } from './relative-clock.svelte.js';
  import { formatScheduleFrequency, nextRunParts, taskName, zoneLabel } from './schedule-format.js';
  import { controlledInput } from './controlled.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let props = $props();
  const uid = $props.id();
  const t = $derived(props.t);
  let createMenuOpen = $state(false);
  let manualOpen = $state(false);
  const catalog = $derived(props.useCatalog(snapshot => snapshot));
  const records = $derived(catalog.records);
  const status = $derived(catalog.status);
  let search = $state('');
  let statusFilter = $state('active');
  let selectedId = $state(null);
  let clearConfirm = $state(false);
  let clearMenu = $state(false);
  let clearing = $state(false);
  // The rows state how long remains, so they read the shared ticking clock rather than a value sampled at mount: a
  // catalog refresh can move the target this text describes.
  const clock = createRelativeClock();
  const detail = createTaskDetail(() => props, () => catalog, () => selectedId ?? undefined, uid);
  const selected = $derived(detail.task);
  const catalogRecord = $derived(detail.record);
  const detailId = $derived(detail.props.id);
  const confirmId = $derived(detail.props.confirmId);
  const setConfirmId = value => detail.props.onConfirm(value);
  const setTab = value => detail.props.onTabChange(value);
  const rowRef = { current: null };
  const createTriggerRef = { current: null };
  let heading = $state(null);
  const clearTriggerRef = { current: null };
  // Set when the confirmation opens: its settled removal can hide the trigger before the Modal returns focus, and so
  // can another client's cleanup.
  let clearFocusPending = false;
  // Set when the removal settles: a readback superseded by `schedule/changed` can publish its rows after the dialog
  // closed, removing the trigger then.
  let clearSettled = false;
  const confirming = $derived(records.find(record => record.id === confirmId));
  // The bulk action's target and count come from the complete catalog, not from the filtered rows: it removes every
  // ended task, whatever the view shows.
  const endedCount = $derived(records.filter(record => record.status === 'ended').length);
  const rowIndex = $derived(new TextSearchIndex(
    records.filter(record => statusFilter === 'all' || record.status === statusFilter)
      .toSorted((left, right) => Date.parse(taskNextRunAt(left)) - Date.parse(taskNextRunAt(right))),
    record => ({ fuzzy: [taskName(record)], substring: [taskSessionId(record), record.prompt] }),
  ));
  const rows = $derived(rowIndex.search(search));
  const showRecommendations = $derived(status === 'ready' && rows.length === 0 && search.trim() === ''
    && (statusFilter === 'active' || statusFilter === 'all'));
  const emptyTitle = $derived(search.trim() !== '' ? 'list.noMatches'
    : statusFilter === 'paused' ? 'list.emptyPaused'
      : statusFilter === 'ended' ? 'list.emptyInactive'
        : statusFilter === 'active' ? 'list.emptyActive' : 'list.empty');
  // The list's frequency line omits a rule zone equal to the host's and otherwise names it.
  const frequencyZone = $derived({ system: Intl.DateTimeFormat().resolvedOptions().timeZone, label: zone => zoneLabel(zone, t) });

  $effect(() => {
    // The detail focuses its own panel; with nothing selected, focus returns to the control that opened it, or to the
    // page heading once that control is gone. An open confirmation owns the focus until it closes.
    if (selectedId !== null || manualOpen || clearConfirm) return;
    untrack(() => {
      if (rowRef.current !== null) {
        const target = rowRef.current.isConnected ? rowRef.current : heading;
        target?.focus();
        rowRef.current = null;
      }
    });
  });

  $effect(() => {
    if (status !== 'ready') return;
    const shownId = selectedId, shown = selected, confirm = confirmId, confirmed = confirming;
    untrack(() => {
      if (shownId !== null && shown === undefined) selectedId = null;
      if (confirm !== null && confirmed === undefined) setConfirmId(null);
    });
  });

  const closeDetails = () => {
    selectedId = null;
    manualOpen = false;
  };
  const createManually = (trigger) => {
    rowRef.current = trigger;
    selectedId = null; manualOpen = true; setTab('rule');
  };

  // The Modal restores focus to the element it captured when it opened; the trigger can be removed or rebuilt while
  // the confirmation is open, so the page points focus at the current control, or the heading when it is gone. A
  // settled removal whose readback lands later unmounts the trigger after the dialog closed, which drops focus to the
  // document body; that handoff is caught by the same effect watching the ended count.
  $effect(() => {
    if (clearConfirm) return;
    const ended = endedCount;
    untrack(() => {
      if (clearFocusPending) {
        clearFocusPending = false;
        const trigger = clearTriggerRef.current;
        if (trigger?.isConnected === true) {
          trigger.focus();
          return;
        }
        clearSettled = false;
        heading?.focus();
        return;
      }
      if (!clearSettled || ended > 0 || document.activeElement !== document.body) return;
      clearSettled = false;
      heading?.focus();
    });
  });

  const confirmClearEnded = () => {
    // The confirmation button stays focusable while the removal runs, so a second press has to be ignored here instead
    // of by `disabled`.
    if (clearing) return;
    clearing = true;
    void props.onClearEnded().finally(() => {
      clearSettled = true;
      clearing = false;
      clearConfirm = false;
    });
  };
  const onKeyDown = (event) => {
    // An Escape that closed a dropdown is already consumed by the Menu's document capture listener. A confirmation's
    // own Escape reaches the Modal's document bubble listener, which runs after this handler, so the `clearConfirm`
    // guard is what keeps this page from also closing the detail while the dialog closes.
    if (event.key !== 'Escape' || event.defaultPrevented || confirmId !== null || clearConfirm
      || selectedId === null && !manualOpen) return;
    event.preventDefault();
    event.stopPropagation();
    closeDetails();
  };
  const clearItems = $derived([{
    id: 'clear-inactive', label: t(clearing ? 'clear.pending' : 'clear.action'),
    icon: trashIcon, danger: true,
    disabled: clearing || status !== 'ready',
  }]);
</script>
{#snippet plusIcon()}<IconPlusOutlineRegular size={13} />{/snippet}
{#snippet searchIcon()}<IconSearchOutlineRegular />{/snippet}
{#snippet trashIcon()}<IconTrashOutlineRegular />{/snippet}
{#snippet sessionIcon()}<ReferenceIconRegular kind="session" size={14} />{/snippet}
{#snippet editIcon()}<IconEditOutlineRegular size={14} />{/snippet}
{#snippet createAnchor()}<Button ref={createTriggerRef} variant="primary" size="sm" className={css.createMore} aria-label={t('host.createMethod')} aria-haspopup="menu" aria-expanded={createMenuOpen} onClick={() => { createMenuOpen = !createMenuOpen; }}><IconChevronDownOutlineRegular size={12} /></Button>{/snippet}
{#snippet createItems()}<MenuItemButton icon={sessionIcon} onSelect={() => { createMenuOpen = false; props.onNewTask(); }}>{t('host.chatCreate')}</MenuItemButton><MenuItemButton icon={editIcon} onSelect={() => { createMenuOpen = false; createManually(createTriggerRef.current); }}>{t('host.manualCreate')}</MenuItemButton>{/snippet}
{#snippet clearAnchor()}<Tooltip label={t('list.more')} side="bottom" portal disabled={clearMenu}>{#snippet children(attach, events)}<Button ref={clearTriggerRef} variant="outline" className={css.catalogMore} aria-label={t('list.more')} aria-haspopup="menu" aria-expanded={clearMenu} aria-busy={clearing} {attach} {...events({ onclick: () => { clearMenu = !clearMenu; } })}><IconEllipsisOutlineRegular /></Button>{/snippet}</Tooltip>{/snippet}
{#snippet confirmFooter()}<div class={css.confirmActions}><Button variant="outline" disabled={clearing} onClick={() => { clearConfirm = false; }}>{t('delete.cancel')}</Button><Button variant="outline" className={css.deleteButton} aria-disabled={clearing} onClick={confirmClearEnded}>{t(clearing ? 'clear.pending' : 'clear.confirm')}</Button></div>{/snippet}
<section class={clsx(css.page, (selected !== undefined || manualOpen) && css.hasDetails)} aria-label={t('title')} data-testid="task-manager-page" onkeydown={onKeyDown}><div class={css.listPane}><div class={css.pageScroll}><div class={css.pageContent}><div class={css.pageHeading}><h1 bind:this={heading} tabindex={-1}>{t('title')}</h1><div class={css.creationActions}><span class={css.createGroup} role="group" aria-label={t('host.create')}><Button variant="primary" size="sm" className={clsx(css.headerAction, css.createPrimary)} icon={plusIcon} onClick={props.onNewTask}>{t('new.action')}</Button><Menu open={createMenuOpen} onClose={() => { createMenuOpen = false; }} align="end" portal autoFocus listClassName={css.createMenu} anchor={createAnchor} children={createItems} /></span></div></div><div class={css.filters}><div class={css.filterTabs} role="group" aria-label={t('statusFilter.label')}>{#each ['active', 'paused', 'ended', 'all'] as value (value)}<button type="button" class={clsx(css.filterTab, statusFilter === value && css.filterTabActive)} aria-pressed={statusFilter === value} onclick={() => { statusFilter = value; }}>{t(value === 'all' ? 'statusFilter.all' : `status.${value}`)}</button>{/each}</div></div><div class={css.searchTools}><div class={css.searchField}><Input type="search" icon={searchIcon} aria-label={t('search.label')} placeholder={t('search.placeholder')} value={search} attach={controlledInput(() => search, (event) => { search = event.target.value; })} />{#if search !== ''}<Button size="sm" className={css.searchClear} aria-label={t('search.clear')} onClick={() => { search = ''; }}><IconCloseOutlineRegular /></Button>{/if}</div>{#if statusFilter !== 'active' && endedCount > 0}<Menu open={clearMenu} onClose={() => { clearMenu = false; }} align="end" portal items={clearItems} onSelect={() => {
  clearMenu = false;
  clearFocusPending = true;
  clearConfirm = true;
}} anchor={clearAnchor} />{/if}</div><div class={clsx(css.list, showRecommendations && css.listWithRecommendations)}>{#if selected === undefined}<CatalogFeedback {status} populated={rows.length > 0} onRetry={props.onRetry} {t} />{/if}{#if status === 'ready' && rows.length === 0}<div class={css.empty} role="status"><ScheduleEmptyIllustration className={css.emptyIllustration} /><h2>{t(emptyTitle)}</h2><Button variant="outline" className={css.emptyAction} onClick={(event) => { createManually(event.currentTarget); }}>{t('empty.action')}</Button></div>{/if}{#if showRecommendations}<ScheduleRecommendations {t} onUse={props.onUseRecommendation} />{/if}<ul class={css.listRows} aria-label={t('list.label')} aria-busy={status === 'loading'}>{#each rows as record (record.id)}{@const nextRunAt = taskNextRunAt(record)}{@const nextRun = nextRunParts(nextRunAt, t('time.locale'), clock.current, t)}<li><Button className={clsx(css.row, selectedId === record.id && css.selectedRow, record.status !== 'active' && css.endedRow)} aria-label={taskName(record)} aria-describedby={`${detailId}-metadata-${record.id}`} aria-expanded={selectedId === record.id} aria-controls={selectedId === record.id ? detailId : undefined} onClick={(event) => {
  rowRef.current = event.currentTarget;
  manualOpen = false;
  selectedId = record.id;
  setTab('rule');
}}><IconClockOutlineRegular className={css.rowGlyph} /><span class={css.rowContent}><span class={css.rowTitle}>{taskName(record)}</span><span class={css.rowSummary} id={`${detailId}-metadata-${record.id}`}>{#if record.status !== 'active'}<span class={css.metadata}>{t(`status.${record.status}`)}</span>{/if}<span class={css.metadata}>{formatScheduleFrequency(record, t, frequencyZone)}</span>{#if record.status === 'active'}<span class={css.metadata}>{t('list.nextPrefix')}<time datetime={nextRunAt}>{nextRun.absolute}</time>{' '}<span class={css.nextRunRelative}>{nextRun.relative}</span></span>{/if}</span></span></Button></li>{/each}</ul></div></div></div></div>{#if manualOpen}<TaskDetail {...detail.props} onCreateTask={props.onCreateTask} onClose={closeDetails} onDeleted={closeDetails} onCreated={(task) => {
  manualOpen = false; search = ''; statusFilter = 'all'; selectedId = task.id; setTab('rule');
}} />{:else if selected !== undefined}<TaskDetail {...detail.props} task={selected} authoritative={catalogRecord !== undefined} onDeleted={closeDetails} onClose={closeDetails} />{/if}<Modal className={css.confirmDialog} contentClassName={css.confirmContent} open={clearConfirm} title={t('clear.title', { count: endedCount })} description={t('clear.description')} closeLabel={t('clear.close')} onClose={() => { if (!clearing) clearConfirm = false; }} footer={confirmFooter} /></section>
