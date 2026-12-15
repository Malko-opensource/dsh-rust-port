import { pinOrderSource } from './ported/packages/client/ui-workspace/src/client/pin-order.js';
import { orderByRecency, reconcileManualOrder } from './ported/packages/client/ui-workspace/src/client/tree-order.js';

export function orderSource(snapshot, currentId) {
  const ids = snapshot.orderSummaries.map(row => row.id);
  const byId = Object.fromEntries(snapshot.orderSummaries.map(row => [row.id, {
    ...row, retainedBy: {mainView: Number(currentId === row.id)}
  }]));
  return pinOrderSource(snapshot.workspaces, {ids, byId}, {
    pinnedSessionIds: snapshot.pinnedSessionIds, archivedSessionIds: snapshot.archivedSessionIds
  });
}

export function accountOrders(source, view) {
  return Object.fromEntries(Object.entries(source.members).map(([key, ids]) => [key,
    view.orderBy === 'updated' ? orderByRecency(ids, source.summaries) :
      reconcileManualOrder(ids, view.sessionOrderByAccount[key], source.summaries, source.rowState)
  ]));
}
