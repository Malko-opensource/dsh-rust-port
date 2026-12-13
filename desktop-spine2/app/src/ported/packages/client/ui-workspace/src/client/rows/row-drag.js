const DRAG_PREVIEW_PROPERTIES = [
    '--dsh-sidebar-row-padding',
    '--dsh-sidebar-label-gap',
    '--dsh-sidebar-paint-inset',
];
const SESSION_DRAG_TYPE = 'application/x-dsh-session';
function rowHalf(e) {
    const rect = e.currentTarget.getBoundingClientRect();
    return e.clientY < rect.top + rect.height / 2 ? 'before' : 'after';
}
export { SESSION_DRAG_TYPE, rowHalf, DRAG_PREVIEW_PROPERTIES };
