import { FrameDiscardedError, FrameFailureError } from "./errors.js";
import { createMediaPresenter } from "./presenters.js";
export function mountElement(element, owner, initialVisible = true) {
    const document = element.ownerDocument;
    const view = document.defaultView;
    if (view === null)
        throw new FrameFailureError('presentation', 'The frame mount needs a live document.');
    if (element.hasAttribute('data-dsh-frame-mount'))
        throw new Error('Native element already has a frame consumer.');
    let disposed = false;
    let explicitVisible = initialVisible;
    let raf;
    let intersecting = false;
    let media;
    let viewportKey;
    let viewportPending;
    let requestedViewport;
    let latestViewport;
    const position = element.style.getPropertyValue('position');
    const isolation = element.style.getPropertyValue('isolation');
    const positionPriority = element.style.getPropertyPriority('position');
    const isolationPriority = element.style.getPropertyPriority('isolation');
    const computedPosition = getComputedStyle(element).position;
    const changePosition = computedPosition === 'static' || computedPosition === '';
    const dirty = () => {
        if (!disposed && raf === undefined)
            raf = view.requestAnimationFrame(flush);
    };
    const setVisible = (visible) => {
        if (explicitVisible === visible)
            return;
        explicitVisible = visible;
        dirty();
    };
    const resize = new ResizeObserver(dirty);
    const intersection = new IntersectionObserver((entries) => {
        for (const entry of entries)
            if (entry.target === element)
                intersecting = entry.isIntersecting;
        dirty();
    });
    const restore = (property, value, priority) => {
        if (value === '')
            element.style.removeProperty(property);
        else
            element.style.setProperty(property, value, priority);
    };
    const dispose = (reason) => {
        if (disposed)
            return;
        disposed = true;
        const ended = reason ?? new FrameDiscardedError('cancelled');
        requestedViewport?.reject(ended);
        requestedViewport = undefined;
        viewportPending?.reject(ended);
        if (raf !== undefined)
            view.cancelAnimationFrame(raf);
        resize.disconnect();
        intersection.disconnect();
        document.removeEventListener('visibilitychange', visibilityChanged);
        view.removeEventListener('resize', dirty);
        media?.dispose();
        media = undefined;
        element.removeAttribute('data-dsh-frame-mount');
        if (changePosition)
            restore('position', position, positionPriority);
        restore('isolation', isolation, isolationPriority);
        owner.report({ kind: 'content', submittedGeneration: undefined });
    };
    const fail = (error) => {
        if (disposed)
            return;
        const failure = error instanceof Error ? error : new FrameFailureError('presentation', String(error));
        try {
            dispose(failure);
        }
        catch (cleanupError) {
            console.error('Frame mount cleanup failed', cleanupError);
        }
        owner.failure(failure);
    };
    const sendViewport = () => {
        if (disposed || viewportPending !== undefined || latestViewport === undefined)
            return false;
        const viewport = latestViewport;
        const key = JSON.stringify(viewport);
        if (viewportKey === key && requestedViewport === undefined)
            return false;
        const completion = requestedViewport ?? Promise.withResolvers();
        requestedViewport = undefined;
        viewportKey = key;
        viewportPending = completion;
        void completion.promise.catch((error) => { fail(error); }).finally(() => {
            viewportPending = undefined;
            if (disposed)
                return;
            if (requestedViewport !== undefined || document.visibilityState === 'hidden')
                sendViewport();
            else if (JSON.stringify(latestViewport) !== viewportKey)
                dirty();
        });
        try {
            void owner.viewport(viewport, completion.promise).then(completion.resolve, completion.reject);
        }
        catch (error) {
            completion.reject(error);
        }
        return true;
    };
    const pushContent = () => { media?.setContent(owner.content()); };
    const requestViewport = () => {
        if (disposed)
            return Promise.reject(new FrameDiscardedError('cancelled'));
        const completion = requestedViewport ??= Promise.withResolvers();
        try {
            synchronize();
        }
        catch (error) {
            completion.reject(error);
            fail(error);
        }
        return completion.promise;
    };
    const synchronize = () => {
        media ??= createMediaPresenter(element, fail, (submittedGeneration) => { owner.report({ kind: 'content', submittedGeneration }); });
        const rect = element.getBoundingClientRect();
        const deviceScaleFactor = view.devicePixelRatio;
        const visible = explicitVisible && element.isConnected && intersecting && document.visibilityState === 'visible'
            && rect.width > 0 && rect.height > 0;
        if (visible)
            media.resume();
        latestViewport = { width: Math.max(1, Math.round(rect.width * deviceScaleFactor)),
            height: Math.max(1, Math.round(rect.height * deviceScaleFactor)), deviceScaleFactor, visible };
        if (!sendViewport())
            pushContent();
    };
    const visibilityChanged = () => {
        if (disposed)
            return;
        if (document.visibilityState !== 'hidden') {
            dirty();
            return;
        }
        try {
            synchronize();
        }
        catch (error) {
            fail(error);
        }
    };
    function flush() {
        raf = undefined;
        if (disposed)
            return;
        try {
            synchronize();
        }
        catch (error) {
            fail(error);
        }
    }
    try {
        element.setAttribute('data-dsh-frame-mount', 'video');
        if (changePosition)
            element.style.position = 'relative';
        element.style.isolation = 'isolate';
        resize.observe(element);
        intersection.observe(element);
        document.addEventListener('visibilitychange', visibilityChanged);
        view.addEventListener('resize', dirty);
        dirty();
    }
    catch (error) {
        dispose();
        throw error;
    }
    return {
        get submittedWindow() { return media?.submittedWindow; },
        present: frame => media?.present(frame), dirty, setVisible, pushContent, requestViewport, dispose,
    };
}
