const GESTURE_GAP_MS = 100;
const DRAG_EDGE_PX = 48;
const DRAG_MAX_SPEED_PX_PER_MS = 1;
const DRAG_STALE_MS = 600;
const DRAG_MAX_STEP_MS = 50;
function verticalWheelPixels(event, page) {
    if (event.ctrlKey || Math.abs(event.deltaX) > Math.abs(event.deltaY))
        return undefined;
    if (event.deltaMode === WheelEvent.DOM_DELTA_LINE)
        return event.deltaY * 16;
    if (event.deltaMode === WheelEvent.DOM_DELTA_PAGE)
        return event.deltaY * page;
    return event.deltaY;
}
function scrollClamped(element, delta) {
    const before = element.scrollTop;
    element.scrollTop = before + delta;
    return element.scrollTop - before;
}
function scrollSplit(viewport, scroller, delta) {
    if (scroller === null) {
        scrollClamped(viewport, delta);
        return;
    }
    if (delta > 0) {
        const rest = delta - scrollClamped(viewport, delta);
        if (rest > 0)
            scrollClamped(scroller, rest);
        return;
    }
    const rest = delta - scrollClamped(scroller, delta);
    if (rest < 0)
        scrollClamped(viewport, rest);
}
function dragVelocity(viewport, scroller, y) {
    const outer = viewport.getBoundingClientRect();
    const inner = scroller?.getBoundingClientRect() ?? outer;
    const top = Math.max(outer.top, inner.top);
    const bottom = Math.min(outer.bottom, inner.bottom);
    const band = Math.min(DRAG_EDGE_PX, (bottom - top) / 2);
    if (band <= 0)
        return 0;
    const speed = (depth) => DRAG_MAX_SPEED_PX_PER_MS * Math.min(1, depth / band);
    if (y < top + band)
        return -speed(top + band - y);
    if (y > bottom - band)
        return speed(y - (bottom - band));
    return 0;
}
function atEnd(viewport) {
    return viewport.scrollHeight - viewport.clientHeight - viewport.scrollTop < 1;
}
export function createScrollHandoff() {
    let scroller = null;
    let releaseViewport;
    let lastSplit = Number.NEGATIVE_INFINITY;
    const handle = (viewport, event) => {
        if (scroller === null || event.defaultPrevented)
            return;
        const delta = verticalWheelPixels(event, viewport.clientHeight);
        if (delta === undefined || delta === 0)
            return;
        const continuing = event.cancelable && event.timeStamp - lastSplit < GESTURE_GAP_MS;
        if (!continuing) {
            const native = atEnd(viewport) && scroller.contains(event.target);
            if (native && (delta > 0 || scroller.scrollTop + delta >= 0))
                return;
            if (!event.cancelable) {
                if (native)
                    scrollClamped(viewport, delta + scroller.scrollTop);
                return;
            }
        }
        event.preventDefault();
        lastSplit = event.timeStamp;
        scrollSplit(viewport, scroller, delta);
    };
    let drag;
    let frame;
    let lastFrame = 0;
    const stopDrag = () => {
        drag = undefined;
        if (frame !== undefined)
            cancelAnimationFrame(frame);
        frame = undefined;
    };
    const step = (viewport, now) => {
        frame = undefined;
        if (drag === undefined || now - drag.at > DRAG_STALE_MS) {
            drag = undefined;
            return;
        }
        const velocity = dragVelocity(viewport, scroller, drag.y);
        if (velocity === 0)
            return;
        scrollSplit(viewport, scroller, velocity * Math.min(Math.max(now - lastFrame, 0), DRAG_MAX_STEP_MS));
        lastFrame = now;
        frame = requestAnimationFrame((time) => { step(viewport, time); });
    };
    const dragOver = (viewport, event) => {
        drag = { y: event.clientY, at: performance.now() };
        if (frame !== undefined || dragVelocity(viewport, scroller, event.clientY) === 0)
            return;
        lastFrame = drag.at;
        frame = requestAnimationFrame((time) => { step(viewport, time); });
    };
    const sectionScroller = {
        bindScrollerRef: (element) => { scroller = element; },
    };
    return {
        bindViewportRef: (element) => {
            releaseViewport?.();
            releaseViewport = undefined;
            if (element === null)
                return;
            const onWheel = (event) => { handle(element, event); };
            const onDragOver = (event) => { dragOver(element, event); };
            const onDragLeave = (event) => {
                if (!element.contains(event.relatedTarget))
                    stopDrag();
            };
            element.addEventListener('wheel', onWheel, { passive: false });
            element.addEventListener('dragover', onDragOver, true);
            element.addEventListener('dragleave', onDragLeave, true);
            element.addEventListener('drop', stopDrag, true);
            element.addEventListener('dragend', stopDrag, true);
            releaseViewport = () => {
                stopDrag();
                element.removeEventListener('wheel', onWheel);
                element.removeEventListener('dragover', onDragOver, true);
                element.removeEventListener('dragleave', onDragLeave, true);
                element.removeEventListener('drop', stopDrag, true);
                element.removeEventListener('dragend', stopDrag, true);
            };
        },
        useSectionScroller: () => sectionScroller,
    };
}
