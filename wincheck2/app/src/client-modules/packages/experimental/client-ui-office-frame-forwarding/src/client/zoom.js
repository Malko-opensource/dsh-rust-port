function contentOffset(element) {
    const bounds = element.getBoundingClientRect(), content = element.firstElementChild?.getBoundingClientRect();
    return content
        ? { x: content.left - bounds.left + element.scrollLeft, y: content.top - bounds.top + element.scrollTop }
        : { x: 0, y: 0 };
}
export function restoreZoomAnchor(element, zoom, anchor) {
    const offset = contentOffset(element);
    element.scrollLeft = anchor.x * zoom + offset.x - anchor.left;
    element.scrollTop = anchor.y * zoom + offset.y - anchor.top;
}
export function documentViewport(scroll, zoom, scale) {
    return {
        x: Math.round(scroll.scrollLeft * 15 / zoom),
        y: Math.round(scroll.scrollTop * 15 / zoom),
        width: Math.max(1, Math.round(scroll.clientWidth * 15 / zoom)),
        height: Math.max(1, Math.round(scroll.clientHeight * 15 / zoom)),
        pixelSize: scale.pixelSize,
        twipSize: scale.twipSize,
    };
}
export function fitZoom(document, viewport, mode) {
    const width = (viewport.width * 15) / document.width;
    return Math.max(0.01, mode === 'width' ? width : Math.min(width, (viewport.height * 15) / document.height));
}
export function bindPinchZoom(element, read, update) {
    let frame = 0, pending = 1, anchor;
    let pinch;
    const captureAnchor = (clientX, clientY, zoom) => {
        const bounds = element.getBoundingClientRect(), left = clientX - bounds.left, top = clientY - bounds.top, offset = contentOffset(element);
        return { x: (element.scrollLeft + left - offset.x) / zoom,
            y: (element.scrollTop + top - offset.y) / zoom, left, top };
    };
    const schedule = () => {
        if (frame !== 0)
            return;
        frame = requestAnimationFrame(() => {
            frame = 0;
            if (read().enabled)
                update(pending, anchor);
        });
    };
    const wheel = (event) => {
        const current = read();
        if (!event.ctrlKey || !current.enabled)
            return;
        event.preventDefault();
        event.stopPropagation();
        if (frame === 0) {
            pending = current.zoom;
            anchor = captureAnchor(event.clientX, event.clientY, current.zoom);
        }
        const delta = event.deltaY * (event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? element.clientHeight : 1);
        pending = Math.max(0.25, Math.min(4, pending * Math.exp(-delta / 300)));
        schedule();
    };
    const touch = (event) => {
        const current = read();
        if (event.touches.length !== 2 || !current.enabled || !event.cancelable) {
            pinch = undefined;
            return;
        }
        const first = event.touches[0], second = event.touches[1], distance = Math.hypot(first.clientX - second.clientX, first.clientY - second.clientY), clientX = (first.clientX + second.clientX) / 2, clientY = (first.clientY + second.clientY) / 2;
        event.preventDefault();
        event.stopPropagation();
        if (distance === 0) {
            pinch = undefined;
            return;
        }
        if (pinch === undefined || pinch.first !== first.identifier || pinch.second !== second.identifier) {
            pinch = { first: first.identifier, second: second.identifier, distance, zoom: current.zoom,
                anchor: captureAnchor(clientX, clientY, current.zoom) };
            return;
        }
        const bounds = element.getBoundingClientRect();
        pending = Math.max(0.25, Math.min(4, pinch.zoom * distance / pinch.distance));
        anchor = { ...pinch.anchor, left: clientX - bounds.left, top: clientY - bounds.top };
        schedule();
    };
    const cancel = () => { pinch = undefined; cancelAnimationFrame(frame); frame = 0; };
    element.addEventListener('wheel', wheel, { passive: false });
    element.addEventListener('touchstart', touch, { passive: false });
    element.addEventListener('touchmove', touch, { passive: false });
    element.addEventListener('touchend', touch, { passive: false });
    element.addEventListener('touchcancel', cancel);
    return () => {
        element.removeEventListener('wheel', wheel);
        element.removeEventListener('touchstart', touch);
        element.removeEventListener('touchmove', touch);
        element.removeEventListener('touchend', touch);
        element.removeEventListener('touchcancel', cancel);
        cancel();
    };
}
