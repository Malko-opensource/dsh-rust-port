<!-- Port of TaskDetailView from packages/client/ui-schedule/src/client/TaskDetail.tsx: one task's rule, saved
     deliveries, edits, runs, and linked Session, with its deletion confirmation dialog. -->
<script>
  import { onMount } from 'svelte';
  import clsx from 'clsx';
  import {
    IconChevronRightOutlineRegular, IconCloseOutlineRegular, IconEllipsisOutlineRegular, IconPauseOutlineRegular, IconPlayOutlineRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import Button from '../../primitives/Button.svelte';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import Modal from '../../primitives/Modal.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import CatalogFeedback from './CatalogFeedback.svelte';
  import DeliveryHistory from './DeliveryHistory.svelte';
  import NewSessionLimit from './NewSessionLimit.svelte';
  import TaskEditorFields from './TaskEditorFields.svelte';
  import { draftTarget, newTaskDraft, projectChoices, reapplyTaskDraft, taskDraft, taskDraftIssue, taskDraftPatch } from './task-editor-draft.js';
  import { timingFromDraft } from './editor-timing.js';
  import { formatAvailableAt, nextRunParts, recordTimeZone } from './schedule-format.js';
  import { sessionLinkState } from '../../client-modules/packages/client/ui-schedule/src/client/session-link.js';
  import { taskNextRunAt, taskSessionId } from '../../client-modules/packages/client/ui-schedule/src/client/task-record.js';
  import { RELATIVE_CLOCK_PERIOD_MS, createRelativeClock } from './relative-clock.svelte.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let props = $props();
  const task = $derived(props.task);
  const id = $derived(props.id);
  const tab = $derived(props.tab);
  const status = $derived(props.status);
  const t = $derived(props.t);
  const hostActions = $derived(props.hostActions);
  const sessions = $derived(props.useSessions(snapshot => snapshot));
  const workspaces = $derived(props.useWorkspaces(snapshot => snapshot));
  const key = $derived(task === undefined ? 'new' : `task:${task.id}`);
  const stored = $derived(props.useStore(state => state.drafts[key]));
  const seed = newTaskDraft();
  const initial = $derived(stored?.initial ?? seed);
  const changes = $derived(stored?.base === undefined ? undefined : taskDraftPatch(stored.draft, stored.base));
  const storedDirty = $derived(changes !== undefined && Object.keys(changes).length > 0);
  const cached = $derived(stored?.base !== undefined && !storedDirty && !stored.pending && stored.failure === undefined
    && stored.base.updatedAt !== task?.updatedAt ? undefined : stored);
  const base = $derived(cached?.base ?? task);
  const input = $derived(cached?.draft ?? (task === undefined ? initial : taskDraft(task)));
  const projects = $derived(projectChoices(workspaces.items, t('host.defaultProject')));
  // Until a directory is chosen, a new form follows the Workspace list as it arrives.
  const draft = $derived(task === undefined && input.cwd === '' ? { ...input, cwd: projects.defaultCwd } : input);
  const dirty = $derived(base === undefined
    ? JSON.stringify(draft) !== JSON.stringify({ ...initial, cwd: initial.cwd || projects.defaultCwd }) : storedDirty);
  const issue = $derived(dirty ? taskDraftIssue(draft, changes) : undefined);
  const valid = $derived(issue === undefined);
  let actionPending = $state(null);
  let actionFailure = $state(null);
  const saving = $derived(cached?.pending === true);
  const pending = $derived(actionPending !== null || saving);
  // A pause, resume, or run would otherwise flash its controls grey between two enabled states.
  const actionHold = $derived(actionPending === 'toggle' || actionPending === 'run');
  const nativeHold = $derived(pending && !actionHold);
  const failure = $derived(!pending && dirty && base !== undefined && task !== undefined && base.updatedAt !== task.updatedAt
    ? 'host.conflict' : actionFailure ?? cached?.failure ?? null);
  let menuOpen = $state(false);
  const moreRef = { current: null };
  let panel = $state(null);
  let scroll = $state(null);
  let mounted = true;
  $effect(() => {
    void tab;
    const measure = () => {
      scroll.style.setProperty('--detail-scrollbar-space', `${scroll.offsetWidth - scroll.clientWidth}px`);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(scroll);
    return () => { observer.disconnect(); };
  });
  onMount(() => {
    mounted = true;
    panel?.focus({ preventScroll: true });
    return () => { mounted = false; };
  });
  const floorEndsAt = $derived(task?.deliveryFloorEndsAt === undefined ? undefined : Date.parse(task.deliveryFloorEndsAt));
  // A sample at the floor's end enables Run now when the interval passes, not up to one period later.
  const clock = createRelativeClock(() => RELATIVE_CLOCK_PERIOD_MS, () => floorEndsAt);
  const now = $derived(clock.current);
  const deletingTask = $derived(task !== undefined && props.deleting.includes(task.id));
  const busy = $derived(pending || deletingTask || task !== undefined && status === 'loading');
  const executionActive = $derived(task?.executionActive === true);
  const deliveryFloor = $derived(floorEndsAt !== undefined && floorEndsAt > now);
  const linkedId = $derived(task === undefined ? undefined : taskSessionId(task));
  const linkedText = $derived(linkedId === undefined ? '' : sessions.byId[linkedId]?.displayTitle ?? linkedId);
  const linkedState = $derived(linkedId === undefined ? 'unavailable' : sessionLinkState(linkedId, sessions, workspaces));
  // The Host refuses to deliver to an archived target Session.
  const targetArchived = $derived(task?.target.kind !== 'new' && linkedState === 'archived');
  // Only the interval needs the row to explain itself: each other cause shows in the detail or is transient.
  const runHeld = $derived(busy || dirty || executionActive || targetArchived || !props.authoritative);
  const nextRunAt = $derived(task === undefined ? '' : taskNextRunAt(task));
  const next = $derived(task === undefined ? undefined : nextRunParts(nextRunAt, t('time.locale'), now, t));
  // SessionListState gives every listed id a byId row.
  const choices = $derived(sessions.ids.map(value => ({ value, label: sessions.byId[value].displayTitle })));
  const setDraft = (value) => {
    props.actions.setDraft(key, { base, draft: value, ...(task === undefined ? { initial } : {}),
      ...(cached?.failure === 'host.conflict' ? { failure: cached.failure } : {}) });
    actionFailure = null;
  };
  const reset = () => { props.actions.clearDraft(key); actionFailure = null; };
  const save = async () => {
    const shown = task, saveKey = key, saveBase = base, saveDraft = draft, saveInitial = initial;
    props.actions.setDraft(saveKey, { base: saveBase, draft: saveDraft, pending: true, ...(shown === undefined ? { initial: saveInitial } : {}) });
    actionFailure = null;
    const existingBase = saveBase;
    const outcome = shown === undefined
      ? await props.onCreateTask({ title: saveDraft.title.trim(), prompt: saveDraft.prompt.trim(),
        timing: timingFromDraft(saveDraft, true), target: draftTarget(saveDraft) })
      : await hostActions.edit({ id: shown.id, action: 'update', patch: taskDraftPatch(saveDraft, existingBase, true),
        expectedUpdatedAt: existingBase.updatedAt ?? null });
    if (outcome === 'saved' || 'created' in outcome) {
      props.actions.clearDraft(saveKey);
      if (mounted && outcome !== 'saved') props.onCreated?.(outcome.created);
      if (mounted && outcome === 'saved') panel?.focus({ preventScroll: true });
    } else props.actions.setDraft(saveKey, { base: saveBase, draft: saveDraft, failure: outcome.failed, ...(shown === undefined ? { initial: saveInitial } : {}) });
  };
  const setActive = async (shown) => {
    // The toggle stays focusable while busy, so a second press is ignored here instead of by `disabled`.
    if (busy) return;
    actionPending = 'toggle';
    const outcome = await hostActions.edit({ id: shown.id, action: 'update', patch: { active: shown.status !== 'active' }, expectedUpdatedAt: shown.updatedAt ?? null });
    if (!mounted) return;
    actionPending = null;
    actionFailure = outcome === 'saved' ? null : outcome.failed;
  };
  const run = async (taskId) => {
    menuOpen = false;
    actionPending = 'run';
    const outcome = await hostActions.run(taskId);
    if (!mounted) return;
    actionPending = null;
    actionFailure = outcome === 'queued' ? null : outcome.failed;
  };
  const onTabKeyDown = (event, value) => {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    event.preventDefault();
    const nextTab = event.key === 'Home' ? 0 : event.key === 'End' ? 1 : value === 'rule' ? 1 : 0;
    props.onTabChange(nextTab === 0 ? 'rule' : 'records');
    const button = event.currentTarget.parentElement?.children[nextTab];
    if (button instanceof HTMLButtonElement) button.focus();
  };
  const confirmDelete = () => {
    const shown = task, deleteKey = key;
    props.onConfirm(null);
    actionPending = 'delete';
    // The refresh that drops the row lands before the outcome, so the owner retains the task until then.
    props.onRetainTask(shown);
    void props.onDelete(shown.id).then((outcome) => {
      if (!mounted) return;
      actionPending = null;
      if (outcome === 'deleted') { props.actions.clearDraft(deleteKey); props.onDeleted(); }
      else props.onRetainTask(null);
    });
  };
</script>
{#snippet moreAnchor()}<Button ref={moreRef} size="sm" className={css.detailIconButton} aria-label={t('detail.more')} aria-haspopup="menu" aria-expanded={menuOpen} onClick={() => { menuOpen = !menuOpen; }}><IconEllipsisOutlineRegular /></Button>{/snippet}
{#snippet moreItems()}<MenuItemButton disabled={runHeld || deliveryFloor} disabledReason={deliveryFloor && !runHeld ? t('host.runAfterInterval', { time: formatAvailableAt(floorEndsAt, t('time.locale'), now) }) : undefined} onSelect={() => { void run(task.id); }}>{t('host.run')}</MenuItemButton><MenuItemButton disabled={busy || dirty || executionActive || !props.authoritative} onSelect={() => {
  // The dialog returns focus to the control that held it on open, not to the removed menu row.
  moreRef.current?.focus();
  menuOpen = false;
  props.onConfirm(task.id);
}}>{t('delete.action')}</MenuItemButton>{/snippet}
{#snippet confirmFooter()}<div class={css.confirmActions}><Button data-modal-autofocus={true} onClick={() => { props.onConfirm(null); }}>{t('delete.cancel')}</Button><Button disabled={busy} onClick={confirmDelete}>{t('delete.confirm')}</Button></div>{/snippet}
<aside bind:this={panel} tabindex={-1} class={css.detail} {id} aria-busy={pending || deletingTask} aria-label={t(task === undefined ? 'host.manualCreate' : 'detail.label')} onkeydown={(event) => {
  if (pending && event.key === 'Escape' && !event.defaultPrevented) { event.preventDefault(); event.stopPropagation(); }
}}><div class={css.detailTabsBar}>{#if task === undefined}<h2 class={css.createTitle}>{t('host.manualCreate')}</h2>{:else}<div class={css.detailTabs} role="tablist" aria-label={t('detail.tabs')}>{#each ['rule', 'records'] as value (value)}<button type="button" role="tab" id={`${id}-${value}-tab`} aria-controls={`${id}-${value}-panel`} tabindex={tab === value ? 0 : -1} aria-selected={tab === value} class={css.detailTab} onkeydown={(event) => { onTabKeyDown(event, value); }} onclick={() => { props.onTabChange(value); }}>{t(value === 'rule' ? 'detail.rule' : 'detail.records')}</button>{/each}</div>{/if}<div class={css.detailActions}>{#if task !== undefined}<Tooltip label={t(task.status === 'active' ? 'host.pause' : 'host.resume')} side="bottom" delayMs={500} portal>{#snippet children(attach, events)}<!-- Native disabling while busy would flash the not-allowed cursor and dimmed icon for the length of the request. --><span use:attach {...events({})}><Button size="sm" className={css.detailIconButton} disabled={dirty || executionActive || task.status === 'ended' || !props.authoritative} aria-disabled={busy || undefined} aria-label={t(task.status === 'active' ? 'host.pause' : 'host.resume')} onClick={() => { void setActive(task); }}>{#if task.status === 'active'}<IconPauseOutlineRegular />{:else}<IconPlayOutlineRegular />{/if}</Button></span>{/snippet}</Tooltip><Menu open={menuOpen} onClose={() => { menuOpen = false; }} align="end" portal autoFocus anchor={moreAnchor} children={moreItems} />{/if}{#if props.onClose !== undefined}<Button size="sm" className={css.detailIconButton} aria-label={t(task === undefined ? 'host.closeCreate' : 'detail.close')} disabled={nativeHold} aria-disabled={actionHold || undefined} onClick={() => { if (!actionHold) props.onClose(); }}><IconCloseOutlineRegular /></Button>{/if}</div></div><div bind:this={scroll} class={clsx(css.detailScroll, tab === 'records' && css.detailRecords)} role={task === undefined ? undefined : 'tabpanel'} id={`${id}-${tab}-panel`} aria-labelledby={task === undefined ? undefined : `${id}-${tab}-tab`} tabindex={0}><CatalogFeedback {status} populated onRetry={props.onRetry} {t} />{#if tab === 'rule'}{#if task !== undefined}<header class={css.detailHeader}><h2 class={css.readonlyName}>{task.title}</h2></header><div class={css.nextRun}><p>{#if task.status === 'active'}{t('detail.nextRun')} <time datetime={nextRunAt}>{next?.absolute}</time>{' '}<span class={css.nextRunRelative}>{next?.relative}</span>{:else}{t(`status.${task.status}`)}{/if}</p></div>{#if linkedId !== undefined && linkedState !== 'available' && task.target.kind === 'session'}<p class={css.detailNotice} role="status">{t(linkedState === 'archived' ? 'detail.sessionArchived' : linkedState === 'loading' ? 'detail.sessionLoading' : 'detail.sessionUnavailable')}</p>{/if}<!-- A refused run states the same cause, so it alone reports a queued or running execution. -->{#if executionActive && failure !== 'host.executionPending'}<p class={css.detailNotice} role="status">{t('host.executionActive')}</p>{/if}{#if dirty && !props.authoritative && status === 'ready' && !deletingTask && failure !== 'detail.missing'}<p class={css.detailNotice} role="status">{t('detail.missing')}</p>{/if}{/if}<!-- A refused run is an expected wait, not a failure of the Host or of the user's input. -->{#if failure === 'host.conflict'}<div class={clsx(css.notice, css.conflictNotice)}><p role="alert">{t(failure)}</p>{#if changes !== undefined && dirty && task !== undefined && props.authoritative && status === 'ready'}<Button variant="outline" size="sm" disabled={busy} onClick={() => {
  props.actions.setDraft(key, { base: task, draft: reapplyTaskDraft(draft, task, changes) });
  actionFailure = null;
  panel?.focus({ preventScroll: true });
}}>{t('host.reapply')}</Button>{/if}</div>{:else if failure === 'host.executionPending'}<p class={css.detailNotice} role="status">{t(failure)}</p>{:else if failure !== null}<p class={css.saveFailure} role="alert">{t(failure)}</p>{/if}<TaskEditorFields {draft} onChange={setDraft} disabled={pending || executionActive || deletingTask} held={actionHold} {projects} original={base} {t} />{#if draft.target === 'new'}<NewSessionLimit load={hostActions.loadNewSessionInterval} {t} />{/if}{#if failure === null && issue !== undefined && issue !== 'incomplete'}<p class={css.saveFailure} role="status">{t(issue)}</p>{/if}{/if}{#if tab === 'records' && task !== undefined}<DeliveryHistory id={task.id} latestMessageId={task.lastDelivery?.messageId} timeZone={recordTimeZone(task)} loadHistory={props.loadHistory} onOpenSession={props.onOpenSession} sessionTitles={Object.fromEntries(choices.map(choice => [choice.value, choice.label]))} availableSessionIds={sessions.ids.filter(value => sessionLinkState(value, sessions, workspaces) === 'available')} {t} />{/if}</div>{#if task !== undefined && (task.target.kind !== 'new' || linkedId !== undefined)}<footer class={css.hostSessionFooter}><span>{t(task.target.kind === 'new' ? 'host.latestConversation' : 'detail.session')}</span>{#if linkedId === undefined || (task.target.kind === 'new_once' && linkedState === 'unavailable')}<span class={css.hostSessionEmpty}>{t('host.sessionAfterFirstRun')}</span>{:else}<Button variant="outline" disabled={linkedState !== 'available'} aria-label={linkedText === linkedId ? t('detail.openSession') : t('detail.openSessionTitle', { title: linkedText })} onClick={() => { props.onOpenSession(linkedId); }}>{linkedText}<IconChevronRightOutlineRegular /></Button>{/if}</footer>{/if}{#if tab === 'rule' || dirty}<footer class={css.saveFooter}><span class={css.saveNotice}>{dirty ? t('rule.unsaved') : ''}</span><Button disabled={nativeHold || task !== undefined && !dirty && failure === null} aria-disabled={actionHold || undefined} onClick={() => { if (actionHold) return; reset(); if (task === undefined) props.onClose?.(); }}>{t('rule.cancel')}</Button><Button variant="primary" disabled={busy || !dirty || !valid || failure === 'host.conflict' || task !== undefined && (!props.authoritative || executionActive)} onClick={() => { void save(); }}>{t(saving ? task === undefined ? 'host.creating' : 'rule.saving' : task === undefined ? 'host.create' : 'rule.save')}</Button></footer>{/if}</aside>{#if task !== undefined}<Modal open={props.confirmId === task.id} className={css.confirmDialog} contentClassName={css.confirmContent} title={t('delete.title')} description={t('delete.description')} closeLabel={t('delete.close')} onClose={() => { props.onConfirm(null); }} footer={confirmFooter}><p class={css.confirmPrompt}>{task.prompt}</p></Modal>{/if}
