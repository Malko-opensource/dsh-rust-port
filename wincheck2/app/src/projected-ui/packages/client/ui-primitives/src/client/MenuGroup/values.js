export function observeStickyMenuGroups(viewport) {
    const groups = [...viewport.querySelectorAll(':scope > [data-menu-group]')].flatMap((section) => {
        const heading = section.querySelector(':scope > [data-menu-group-heading]');
        const start = section.querySelector(':scope > [data-menu-group-start]');
        return heading === null || start === null ? [] : [{
                section, heading, start, atTop: false, above: false, topTime: -Infinity, aboveTime: -Infinity,
            }];
    });
    if (groups.length === 0 || typeof IntersectionObserver === 'undefined' || typeof ResizeObserver === 'undefined') {
        return () => { };
    }
    const sections = new Map(groups.map(group => [group.section, group]));
    const starts = new Map(groups.map(group => [group.start, group]));
    let disposed = false;
    let stripObserver;
    let viewportHeight;
    const render = (group) => {
        const stuck = group.atTop && group.above;
        if (group.heading.hasAttribute('data-stuck') !== stuck)
            group.heading.toggleAttribute('data-stuck', stuck);
    };
    const startObserver = new IntersectionObserver((entries) => {
        if (disposed)
            return;
        for (const entry of entries) {
            const group = starts.get(entry.target);
            if (!group || entry.rootBounds === null || entry.time < group.aboveTime)
                continue;
            group.above = entry.boundingClientRect.top < entry.rootBounds.top;
            group.aboveTime = entry.time;
            render(group);
        }
    }, { root: viewport, threshold: [0, 1] });
    for (const { start } of groups)
        startObserver.observe(start);
    const sizeObserver = new ResizeObserver((entries) => {
        if (disposed)
            return;
        for (const entry of entries) {
            if (entry.target !== viewport || entry.contentRect.height === viewportHeight)
                continue;
            viewportHeight = entry.contentRect.height;
            stripObserver?.disconnect();
            const observer = new IntersectionObserver((intersections) => {
                if (disposed || stripObserver !== observer)
                    return;
                for (const intersection of intersections) {
                    const group = sections.get(intersection.target);
                    if (!group || intersection.rootBounds === null)
                        continue;
                    const top = intersection.rootBounds.top;
                    if (intersection.time >= group.topTime) {
                        group.atTop = intersection.isIntersecting && intersection.boundingClientRect.bottom > top;
                        group.topTime = intersection.time;
                    }
                    if (intersection.time >= group.aboveTime) {
                        group.above = intersection.boundingClientRect.top < top;
                        group.aboveTime = intersection.time;
                    }
                    render(group);
                }
            }, { root: viewport, rootMargin: `0px 0px ${Math.min(1, viewportHeight) - viewportHeight}px 0px`, threshold: 0 });
            stripObserver = observer;
            for (const { section } of groups)
                observer.observe(section);
        }
    });
    sizeObserver.observe(viewport);
    return () => {
        if (disposed)
            return;
        disposed = true;
        startObserver.disconnect();
        stripObserver?.disconnect();
        sizeObserver.disconnect();
        for (const { heading } of groups) {
            if (heading.hasAttribute('data-stuck'))
                heading.removeAttribute('data-stuck');
        }
    };
}
