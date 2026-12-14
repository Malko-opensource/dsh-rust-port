// Client copy of the read side of packages/experimental/timeline/src/controls.ts: which pause/resume request a
// control shows as waiting, retryable or settled.
/** An elapsed wait permits an explicit retry; it never proves success or failure. */
export const CONTROL_WAIT_MS = 2 * 60000;

function sameControlTarget(left, right) {
  return left.kind === right.kind && left.kind !== 'report' && right.kind !== 'report' && left.tree === right.tree &&
    (left.kind !== 'task' || (right.kind === 'task' && left.task === right.task));
}

export function latestControl(annotations, target) {
  return annotations.findLast(item => item.control !== undefined && sameControlTarget(item.target, target));
}

export function controlTargetsOverlap(left, right, trees) {
  if (left.kind === 'report' || right.kind === 'report' || left.tree !== right.tree) return false;
  if (left.kind === 'tree' || right.kind === 'tree') return true;
  const tree = trees.find(tree => tree.id === left.tree);
  const contains = (parent, child) => {
    const seen = new Set();
    let id = child;
    while (id !== null && !seen.has(id)) {
      if (id === parent) return true;
      seen.add(id);
      id = tree?.tasks.find(task => task.id === id)?.parent ?? null;
    }
    return false;
  };
  return contains(left.task, right.task) || contains(right.task, left.task);
}

export function pendingControl(annotations, target, trees, now) {
  return annotations.findLast(item => item.control?.outcome === null && now - item.createdAt < CONTROL_WAIT_MS &&
    controlTargetsOverlap(item.target, target, trees));
}
