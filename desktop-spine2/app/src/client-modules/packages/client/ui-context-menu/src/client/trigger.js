export function createContextMenuBindings(open, active) {
    return {
        getTriggerProps(target, handlers = {}, opener) {
            if (target === undefined)
                return handlers;
            const show = (event, x, y) => {
                if (event.defaultPrevented || !active())
                    return;
                const captured = typeof target === 'function' ? target() : target;
                event.preventDefault();
                event.stopPropagation();
                event.currentTarget.focus({ preventScroll: true });
                if (opener === undefined)
                    open(captured, { x, y });
                else
                    open(captured, { x, y }, opener);
            };
            return {
                ...handlers,
                tabIndex: handlers.tabIndex ?? 0,
                onContextMenu(event) {
                    handlers.onContextMenu?.(event);
                    const rect = event.clientX === 0 && event.clientY === 0 ? event.currentTarget.getBoundingClientRect() : undefined;
                    show(event, rect?.left ?? event.clientX, rect?.bottom ?? event.clientY);
                },
                onKeyDown(event) {
                    handlers.onKeyDown?.(event);
                    if (event.defaultPrevented || event.repeat || (event.nativeEvent ?? event).isComposing || event.ctrlKey || event.altKey || event.metaKey
                        || !(event.key === 'ContextMenu' || event.key === 'F10' && event.shiftKey))
                        return;
                    const rect = event.currentTarget.getBoundingClientRect();
                    show(event, rect.left, rect.bottom);
                },
            };
        },
    };
}
