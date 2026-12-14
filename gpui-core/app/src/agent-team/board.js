// The task ordering and progress helpers of packages/client/ui-agent-team/src/client/TeamBoard.tsx:30-80 @ 841f76d,
// shared by the section body (TeamBoard.svelte) and the progress beside its title (TeamProgress.svelte).

/** Tasks the list shows before its fold control holds the rest back. */
export const FOLD_LIMIT = 5;

export const NO_TASKS = [];

export const statusKeys = {
  pending: 'status.pending', in_progress: 'status.in_progress', completed: 'status.completed',
};

export const dotStates = {
  pending: 'idle', in_progress: 'ongoing', completed: 'done',
};

export function visibleTasks(team) {
  return team.tasks.filter(task => task.status !== 'deleted');
}

/**
 * Order the tasks for the list: the ones in progress, then the pending ones,
 * each in source order, then the completed ones with the latest in source
 * order first. A task carries no completion time, so source order stands in
 * for it.
 * @param tasks - the visible tasks in source order.
 * @returns the tasks in display order.
 */
export function listOrder(tasks) {
  return [
    ...tasks.filter(task => task.status === 'in_progress'),
    ...tasks.filter(task => task.status === 'pending'),
    ...tasks.filter(task => task.status === 'completed').reverse(),
  ];
}

export function progressLabel(tasks, t) {
  const completed = tasks.filter(task => task.status === 'completed').length;
  const active = tasks.filter(task => task.status === 'in_progress').length;
  const pending = tasks.length - completed - active;
  return [
    ...completed > 0 ? [t('progress.completed', { count: completed })] : [],
    ...active > 0 ? [t('progress.active', { count: active })] : [],
    ...pending > 0 ? [t('progress.pending', { count: pending })] : [],
  ].join(' · ');
}
