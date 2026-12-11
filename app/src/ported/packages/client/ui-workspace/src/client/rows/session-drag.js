import { pinCurrentBlank } from "../tree-order.js";
function sessionDragOrder(order, rows, drag, over) {
    const source = rows.find(row => row.id === drag.sessionId);
    const target = rows.find(row => row.id === over.id);
    if (source === undefined || target === undefined || source.blank
        || source.pinned !== drag.pinned || target.pinned !== drag.pinned
        || source.id === target.id || !order.includes(source.id))
        return;
    const section = rows.filter(row => row.pinned === drag.pinned);
    const sourceIndex = section.findIndex(row => row.id === source.id);
    const withoutSource = section.filter(row => row.id !== source.id);
    const insertAt = withoutSource.findIndex(row => row.id === target.id) + (over.half === 'after' ? 1 : 0);
    if (insertAt === sourceIndex)
        return;
    const next = order.filter(id => id !== source.id);
    const targetIndex = next.indexOf(target.id);
    if (targetIndex === -1)
        return;
    next.splice(targetIndex + (over.half === 'after' ? 1 : 0), 0, source.id);
    return pinCurrentBlank(next, rows.find(row => row.blank)?.id);
}
export { sessionDragOrder };
