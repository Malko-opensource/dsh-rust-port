import { onMount, onDestroy, untrack } from 'svelte';
import { FLOAT_MIN_SIZE, clampSizes, FLOAT_DEFAULT_SIZE } from './client-modules/packages/client/ui-dockkit/src/client/engine/constraints.js';
import { boundedResize, FLOAT_RESISTANCE, legalFloatRect, movedRect, resistedRect, resizedRect, unresistedRect, containsPoint, dividerSizes, floatRectAt, insertionIndex, passedThreshold, zoneInRect } from './client-modules/packages/client/ui-dockkit/src/client/engine/geometry.js';
import { launchVelocity, SPRING_DEADLINE_MS, SPRING_MAX_FRAME_MS, SPRING_MAX_VELOCITY, SPRING_STALL_MS, springSettled, stepSpring } from './ported/packages/client/ui-dockkit/src/client/engine/spring.ts';
import { floatRect, getPane, getSplit } from './client-modules/packages/client/ui-dockkit/src/client/engine/tree.js';
import { fitOf, measurePaneFits, paneElements, sameFits } from './client-modules/packages/client/ui-dockkit/src/client/components/measure.js';
export function capturePointer(element, pointerId) {
    if (typeof element.setPointerCapture !== 'function')
        return;
    element.setPointerCapture(pointerId);
}
export function followPointer(element, pointerId, followers) {
    capturePointer(element, pointerId);
    const controller = new AbortController();
    const { signal } = controller;
    element.dataset.dockkitPointer = String(pointerId);
    signal.addEventListener('abort', () => {
        if (element.dataset.dockkitPointer === String(pointerId))
            delete element.dataset.dockkitPointer;
    }, { once: true });
    const own = (event) => event.pointerId === pointerId;
    window.addEventListener('pointermove', (event) => { if (own(event))
        followers.move(event); }, { signal });
    window.addEventListener('pointerup', (event) => {
        if (!own(event))
            return;
        controller.abort();
        followers.up(event);
    }, { signal });
    window.addEventListener('pointercancel', (event) => {
        if (!own(event))
            return;
        controller.abort();
        followers.cancel();
    }, { signal });
    return () => { controller.abort(); };
}
export function useGesture(reset) {
    const inFlight = { current: undefined };
    onDestroy(() => { inFlight.current?.stop(); });
    return (element, pointerId, followers) => {
        inFlight.current?.end();
        const settle = () => {
            inFlight.current = undefined;
            reset();
        };
        const stop = followPointer(element, pointerId, {
            move: followers.move,
            up: (event) => {
                settle();
                followers.up(event);
            },
            cancel: settle,
        });
        inFlight.current = {
            stop,
            end: () => {
                stop();
                settle();
            },
        };
    };
}
function draggedRect(drag, x, y) {
    const dx = x - drag.originX;
    const dy = y - drag.originY;
    return drag.mode === 'move'
        ? movedRect(drag.rect, dx, dy)
        : resizedRect(drag.rect, dx, dy, FLOAT_MIN_SIZE);
}
function sameRect(a, b) {
    return a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height;
}
function raised(state, paneId) {
    return state.activePaneId === paneId && state.floats.at(-1) === paneId;
}
function floatBounds() {
    const root = document.documentElement;
    const windows = root.hasAttribute('data-windows-titlebar');
    // Desktop publishes the caption height in pixels on the root's inline style;
    // a root without it keeps the 20px floor.
    const caption = windows && !root.hasAttribute('data-fullscreen')
        ? Number.parseFloat(root.style.getPropertyValue('--dsh-windows-titlebar-height')) : 0;
    return { top: windows ? (Number.isFinite(caption) ? caption : 0) + 20 : 0, width: window.innerWidth, height: window.innerHeight };
}
function reducedMotion() {
    return typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}
function sampleDrawn(samples, t, rect) {
    samples.push({ t, x: rect.x, y: rect.y });
    while (t - samples[0].t > VELOCITY_WINDOW_MS)
        samples.shift();
}
function releaseVelocity(samples) {
    const first = samples[0];
    const last = samples[samples.length - 1];
    if (last.t === first.t)
        return { x: 0, y: 0 };
    const rate = (travel) => Math.max(-SPRING_MAX_VELOCITY, Math.min(SPRING_MAX_VELOCITY, travel / (last.t - first.t) * 1000));
    return { x: rate(last.x - first.x), y: rate(last.y - first.y) };
}
const VELOCITY_WINDOW_MS = 100;
export function floatStyle(rect, lifted) {
    if (lifted)
        return { left: rect.x, top: rect.y, width: rect.width, height: rect.height };
    return {
        '--dsh-dockkit-float-x': `${rect.x}px`,
        '--dsh-dockkit-float-y': `${rect.y}px`,
        '--dsh-dockkit-float-width': `${rect.width}px`,
        '--dsh-dockkit-float-height': `${rect.height}px`,
    };
}
export function createFloatGestures(readState, readIntents) {
    let livePreview = $state.raw(undefined);
    let liveBounds = $state.raw(floatBounds());
    const setPreview = v => { livePreview = v; };
    const setBounds = v => { liveBounds = v; };
    const area = { current: untrack(() => liveBounds) }, latest = { get current() { return readState(); } }, settling = { current: undefined };
    const begin = useGesture(() => { setPreview(undefined); });
    const cancelSettling = () => {
        const running = settling.current;
        if (running === undefined)
            return false;
        cancelAnimationFrame(running.frame);
        settling.current = undefined;
        return true;
    };
    onMount(() => {
        const resize = () => {
            if (cancelSettling())
                setPreview(undefined);
            area.current = floatBounds();
            setBounds(area.current);
        };
        window.addEventListener('resize', resize);
        return () => {
            window.removeEventListener('resize', resize);
            cancelSettling();
        };
    });
    const frame = () => {
        const running = settling.current;
        const now = performance.now();
        const gap = now - running.last;
        running.last = now;
        const layout = latest.current;
        const recorded = layout.floats.includes(running.paneId)
            && sameRect(legalFloatRect(floatRect(getPane(layout, running.paneId)), area.current), running.target);
        if (recorded && gap <= SPRING_STALL_MS && now - running.started < SPRING_DEADLINE_MS) {
            const dt = Math.min(gap, SPRING_MAX_FRAME_MS) / 1000;
            running.x = stepSpring(running.x, running.target.x, dt);
            running.y = stepSpring(running.y, running.target.y, dt);
            if (!springSettled(running.x, running.target.x) || !springSettled(running.y, running.target.y)) {
                setPreview({ paneId: running.paneId, rect: { ...running.target, x: running.x.position, y: running.y.position } });
                running.frame = requestAnimationFrame(frame);
                return;
            }
        }
        settling.current = undefined;
        setPreview(undefined);
    };
    const settle = (paneId, from, target, velocity) => {
        const axis = (position, goal, speed) => ({ position, velocity: launchVelocity(position, goal, speed, FLOAT_RESISTANCE) });
        const now = performance.now();
        settling.current = {
            paneId, target, started: now, last: now,
            x: axis(from.x, target.x, velocity.x), y: axis(from.y, target.y, velocity.y),
            frame: requestAnimationFrame(frame),
        };
        setPreview({ paneId, rect: from });
    };
    return () => {
        const state = readState(), intents = readIntents(), preview = livePreview, bounds = liveBounds;
        const raise = (paneId) => {
            if (raised(state, paneId))
                return;
            intents.focusPane(paneId);
        };
        const rectOf = (paneId, stored) => preview?.paneId === paneId ? preview.rect : legalFloatRect(stored, bounds);
        const drag = (mode, paneId, event) => {
            // The press stops here: the panel's own press-to-focus would record a focus
            // entry before the drag's, and the release below decides which one it is.
            event.stopPropagation();
            // A press during its own return takes the panel from where it is drawn;
            // another panel's return ends at its target.
            const drawn = settling.current?.paneId === paneId ? preview?.rect : undefined;
            if (cancelSettling() && drawn === undefined)
                setPreview(undefined);
            area.current = floatBounds();
            const reduce = reducedMotion();
            const shown = drawn ?? legalFloatRect(floatRect(getPane(state, paneId)), area.current);
            const rect = mode === 'move' && !reduce ? unresistedRect(shown, area.current) : shown;
            const start = { mode, originX: event.clientX, originY: event.clientY, rect };
            /** The rectangle to draw for a pointer position, and the legal one a release there records. */
            const reached = (x, y) => {
                const desired = draggedRect(start, x, y);
                if (mode === 'resize') {
                    // A resize keeps its origin, which lies outside the viewport when the
                    // press caught a return or the viewport shrank mid-gesture; the
                    // release records the legal rectangle and springs the panel there.
                    const resized = boundedResize(desired, area.current, FLOAT_MIN_SIZE);
                    const legal = legalFloatRect(resized, area.current);
                    return { drawn: reduce ? legal : resized, legal };
                }
                const legal = legalFloatRect(desired, area.current);
                return { drawn: reduce ? legal : resistedRect(desired, area.current), legal };
            };
            const pressed = reached(event.clientX, event.clientY);
            const samples = [];
            sampleDrawn(samples, performance.now(), pressed.drawn);
            begin(event.currentTarget, event.pointerId, {
                move: (moved) => {
                    const { drawn } = reached(moved.clientX, moved.clientY);
                    sampleDrawn(samples, performance.now(), drawn);
                    setPreview({ paneId, rect: drawn });
                },
                up: (released) => {
                    const { drawn, legal } = reached(released.clientX, released.clientY);
                    sampleDrawn(samples, performance.now(), drawn);
                    if (sameRect(legal, pressed.legal))
                        raise(paneId);
                    else if (mode === 'move')
                        intents.moveFloat(paneId, legal.x, legal.y);
                    else
                        intents.resizeFloat(paneId, legal);
                    if (!sameRect(drawn, legal))
                        settle(paneId, drawn, legal, releaseVelocity(samples));
                },
            });
        };
        return { preview, raise, drag, rectOf };
    };
}
const NO_PREVIEW = { draggingTabId: undefined, dropTarget: undefined, sizes: undefined };
const SIZE_TOLERANCE = 1e-9;
function hitTest(root, x, y, tabId, canSplit, fits, dropZones) {
    for (const [paneId, pane] of paneElements(root)) {
        const rect = pane.getBoundingClientRect();
        if (!containsPoint(rect, x, y))
            continue;
        const strip = pane.querySelector('[data-dockkit-strip]');
        if (strip !== null && containsPoint(strip.getBoundingClientRect(), x, y)) {
            const tabs = [...strip.querySelectorAll('[data-dockkit-tab]')];
            const index = insertionIndex(tabs.map(tab => tab.getBoundingClientRect()), x);
            const sourceIndex = tabs.findIndex(tab => tab.dataset.dockkitTab === tabId);
            if (sourceIndex >= 0 && (index === sourceIndex || index === sourceIndex + 1))
                return undefined;
            return { kind: 'strip', paneId, index };
        }
        const zone = dropZones === 'horizontal'
            ? canSplit && fitOf(fits, paneId).row
                ? x < rect.x + rect.width / 2 ? 'left' : 'right'
                : 'center'
            : zoneInRect(rect, x, y);
        if (zone !== 'center') {
            const fit = fitOf(fits, paneId);
            const room = zone === 'left' || zone === 'right' ? fit.row : fit.column;
            if (!canSplit || !room)
                return undefined;
        }
        return { kind: 'zone', paneId, zone };
    }
    return undefined;
}
function draggedSizes(drag, x, y, minimum) {
    const moved = (drag.axis === 'row' ? x : y) - drag.origin;
    const delta = drag.extent > 0 ? moved / drag.extent : 0;
    return clampSizes(dividerSizes(drag.sizes, drag.index, delta), minimum);
}
function sameSizes(a, b) {
    return a.length === b.length && a.every((size, index) => {
        const other = b[index];
        return other !== undefined && Math.abs(size - other) < SIZE_TOLERANCE;
    });
}
export function createDockGestures(readRoot, readState, readOptions) {
    const surface = { get current() { return readRoot() ?? null; } };
    let preview = $state.raw(NO_PREVIEW), fits = $state.raw(new Map());
    const setPreview = v => { preview = v; };
    const setFits = f => { fits = untrack(() => f(fits)); };
    const hideSplitWhenBlocked = false;
    const begin = useGesture(() => { setPreview(NO_PREVIEW); });
    const withSurface = (use) => {
        const root = surface.current;
        /* v8 ignore next -- ref-null guard: the surface div renders unconditionally. */
        if (root === null)
            return;
        use(root);
    };
    const remeasure = () => {
        withSurface((root) => {
            const next = measurePaneFits(root, hideSplitWhenBlocked);
            setFits(current => sameFits(current, next) ? current : next);
        });
    };
    $effect(() => {
        readState();
        readOptions().canSplit;
        const root = surface.current;
        if (!root)
            return;
        const fallback = () => {
            if (typeof ResizeObserver === 'undefined')
                remeasure();
        };
        const observe = () => {
            const root = surface.current;
            if (root === null || typeof ResizeObserver === 'undefined')
                return undefined;
            // A layout change can replace a selected tab's pane and strip. Measure its
            // initial fit before paint; parent width changes need only the resize delivery.
            remeasure();
            const observer = new ResizeObserver(remeasure);
            observer.observe(root);
            // A divider can resize a pane without resizing the surface. At fixed pane
            // width, changing the strip controls takes space from its chips or its fill.
            for (const box of root.querySelectorAll('[data-dockkit-pane], [data-dockkit-strip], [data-dockkit-strip-tabs], [data-dockkit-strip-fill]')) {
                observer.observe(box, { box: 'border-box' });
            }
            return () => { observer.disconnect(); };
        };
        fallback();
        return observe();
    });
    return () => {
        const state = readState();
        const { canSplit, intents, minPaneFraction, dropZones } = readOptions();
        const splitBlock = (paneId) => {
            if (!canSplit)
                return 'budget';
            return fitOf(fits, paneId).row ? undefined : 'width';
        };
        return { preview, fits, splitBlock, onTabPressed: (tabId, event) => {
                withSurface((root) => {
                    const startX = event.clientX;
                    const startY = event.clientY;
                    let dragging = false;
                    begin(event.currentTarget, event.pointerId, {
                        move: (moved) => {
                            if (!dragging) {
                                if (!passedThreshold(startX, startY, moved.clientX, moved.clientY))
                                    return;
                                dragging = true;
                            }
                            setPreview({
                                ...NO_PREVIEW,
                                draggingTabId: tabId,
                                dropTarget: hitTest(root, moved.clientX, moved.clientY, tabId, canSplit, fits, dropZones),
                            });
                        },
                        up: (released) => {
                            if (!dragging)
                                return;
                            const target = hitTest(root, released.clientX, released.clientY, tabId, canSplit, fits, dropZones);
                            if (target === undefined) {
                                if (containsPoint(root.getBoundingClientRect(), released.clientX, released.clientY))
                                    return;
                                intents.floatTab(tabId, floatRectAt(released.clientX, released.clientY, FLOAT_DEFAULT_SIZE));
                                return;
                            }
                            if (target.kind === 'strip')
                                intents.placeTab(tabId, target.paneId, target.index);
                            else
                                intents.dropTab(tabId, target.paneId, target.zone);
                        },
                    });
                });
            }, onDividerPressed: (splitId, index, event) => {
                const container = event.currentTarget.parentElement;
                /* v8 ignore next -- a divider is rendered as a child of its split's element. */
                if (container === null)
                    return;
                const split = getSplit(state, splitId);
                const box = container.getBoundingClientRect();
                const drag = {
                    splitId,
                    index,
                    axis: split.axis,
                    origin: split.axis === 'row' ? event.clientX : event.clientY,
                    extent: split.axis === 'row' ? box.width : box.height,
                    sizes: split.sizes,
                };
                // A release that left the fractions where they were — a click on the
                // divider, a drag returned to its start, or one pushed further into the
                // clamp — is not a resize and reports nothing.
                begin(event.currentTarget, event.pointerId, {
                    move: (moved) => {
                        setPreview({ ...NO_PREVIEW, sizes: { splitId, sizes: draggedSizes(drag, moved.clientX, moved.clientY, minPaneFraction) } });
                    },
                    up: (released) => {
                        const sizes = draggedSizes(drag, released.clientX, released.clientY, minPaneFraction);
                        if (sameSizes(sizes, drag.sizes))
                            return;
                        intents.resizeSplit(splitId, sizes);
                    },
                });
            } };
    };
}
