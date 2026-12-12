// Port of useTaskDetail from packages/client/ui-schedule/src/client/TaskDetail.tsx @ 841f76d, as a rune module: the
// selected-task state the Tasks page and task tabs share. The shown task comes from the catalog, an unsaved form's CAS
// baseline, or a confirmed deletion. The view and confirmation reset when selection changes; the entry's store retains
// unsaved fields by task identity. Call it while a component initializes.
import { untrack } from 'svelte';
import { taskDraftPatch } from './task-editor-draft.js';

/**
 * Own one task detail's selected tab, confirmation, and retained catalog row.
 * @param {() => object} injected - detail actions, localized copy, and framework readers (the owner's props).
 * @param {() => object} catalog - the owner's authoritative task catalog snapshot.
 * @param {() => string | undefined} taskId - task the owner selected, or undefined when it selected none.
 * @param {string} id - element id shared by the detail panels and any control that points at them.
 * @returns {{ readonly record: object | undefined, readonly task: object | undefined, readonly props: object }}
 */
export function createTaskDetail(injected, catalog, taskId, id) {
  let retained = $state.raw(null);
  let tab = $state('rule');
  let confirmId = $state(null);
  const setRetained = (task) => { retained = task; };
  const setTab = (value) => { tab = value; };
  const setConfirmId = (value) => { confirmId = value; };
  const savedDraft = $derived.by(() => {
    const shown = taskId();
    return injected().useStore(state => shown === undefined ? undefined : state.drafts[`task:${shown}`]);
  });
  // The reset is keyed by the task id itself, as the original's `[taskId]` effect: a new snapshot of the same selection
  // (a tab's layout update allocating a new navigation) keeps the view.
  const shownId = $derived(taskId());
  let first = true;
  $effect.pre(() => {
    void shownId;
    if (first) { first = false; return; }
    untrack(() => {
      retained = null;
      tab = 'rule';
      confirmId = null;
    });
  });
  const record = $derived.by(() => {
    const shown = taskId();
    return shown === undefined ? undefined : catalog().records.find(item => item.id === shown);
  });
  const task = $derived.by(() => {
    const edited = record === undefined && savedDraft?.base !== undefined
      && Object.keys(taskDraftPatch(savedDraft.draft, savedDraft.base)).length > 0
      ? savedDraft.base : undefined;
    return record ?? edited ?? (retained !== null && retained.id === taskId() ? retained : undefined);
  });
  const props = $derived({
    ...injected(),
    status: catalog().status,
    deleting: catalog().deleting,
    id,
    onRetainTask: setRetained,
    tab,
    onTabChange: setTab,
    confirmId,
    onConfirm: setConfirmId,
  });
  return {
    get record() { return record; },
    get task() { return task; },
    get props() { return props; },
  };
}
