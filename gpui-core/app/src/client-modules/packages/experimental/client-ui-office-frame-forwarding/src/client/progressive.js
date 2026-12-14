import { pageRectangles } from "./pages.js";
import { MAX_OFFICE_PIXEL_DIMENSION } from "../render-limits.js";
export function previewPages(info) {
    if (info.documentType === 'text')
        return pageRectangles(info.rectangles).map((page, index) => ({ ...page, index }));
    if (info.documentType === 'presentation')
        return info.parts.map(({ index: part }, index) => ({ index, part, x: 0, y: 0, width: info.width, height: info.height }));
    return [];
}
export function pageOrder(count, anchor) {
    const start = Math.max(0, Math.min(count - 1, anchor)), order = [];
    if (count === 0)
        return order;
    order.push(start);
    for (let distance = 1; order.length < count; distance++) {
        if (start + distance < count)
            order.push(start + distance);
        if (start - distance >= 0)
            order.push(start - distance);
    }
    return order;
}
export function visiblePage(pages, top, part) {
    const slide = pages.findIndex(page => page.part === part);
    if (slide >= 0)
        return slide;
    return Math.max(0, pages.findLastIndex(page => page.y <= top));
}
export class ProgressivePages {
    layer;
    pages;
    load;
    ready;
    failure;
    canvases = new Map();
    styles = new WeakMap();
    sizes;
    order = [];
    zoom = 1;
    part = 0;
    enabled = false;
    disposed = false;
    scheduled = 0;
    running;
    epoch = 0;
    hole;
    constructor(layer, pages, maxBytes, load, ready, failure) {
        this.layer = layer;
        this.pages = pages;
        this.load = load;
        this.ready = ready;
        this.failure = failure;
        const area = pages.reduce((sum, page) => sum + page.width * page.height, 0);
        const scale = Math.min(1 / 15, Math.sqrt(Math.max(0, maxBytes / 4 - pages.length) / Math.max(1, area)));
        this.sizes = pages.map((page) => {
            const ratio = Math.min(scale, MAX_OFFICE_PIXEL_DIMENSION / page.width, MAX_OFFICE_PIXEL_DIMENSION / page.height);
            return { width: Math.max(1, Math.floor(page.width * ratio)), height: Math.max(1, Math.floor(page.height * ratio)) };
        });
        if (this.sizes.reduce((sum, size) => sum + size.width * size.height * 4, 0) > maxBytes)
            throw new Error('Office page previews exceed the configured cache budget.');
    }
    viewport(anchor, zoom, part, loadSlide = true) {
        if (this.disposed)
            return;
        this.enabled = true;
        const reposition = this.zoom !== zoom || this.part !== part;
        this.zoom = zoom;
        this.part = part;
        this.order = this.pages[anchor]?.part === undefined ? pageOrder(this.pages.length, anchor) : loadSlide ? [anchor] : [];
        if (reposition)
            for (const [index, canvas] of this.canvases)
                this.position(canvas, this.pages[index]);
        if (this.order.length !== 0 && !this.canvases.has(anchor) && this.running === undefined) {
            cancelAnimationFrame(this.scheduled);
            this.scheduled = 0;
            this.start();
        }
        else
            this.schedule();
    }
    position(canvas, page) {
        const scale = this.zoom / 15;
        const position = `position:absolute;left:${page.x * scale}px;top:${page.y * scale}px;width:${page.width * scale}px;height:${page.height * scale}px;pointer-events:none`;
        const hidden = page.part !== undefined && page.part !== this.part, hole = this.hole;
        let clipPath = '';
        if (hole !== undefined) {
            const x = Math.max(page.x, hole.x) - page.x, y = Math.max(page.y, hole.y) - page.y;
            const right = Math.min(page.x + page.width, hole.x + hole.width) - page.x;
            const bottom = Math.min(page.y + page.height, hole.y + hole.height) - page.y;
            if (right > x && bottom > y)
                clipPath = `path(evenodd, "M0 0H${page.width * scale}V${page.height * scale}H0Z M${x * scale} ${y * scale}H${right * scale}V${bottom * scale}H${x * scale}Z")`;
        }
        const previous = this.styles.get(canvas);
        if (previous?.position !== position) {
            canvas.style.cssText = clipPath === '' ? position : `${position};clip-path:${clipPath}`;
        }
        else if (previous.clipPath !== clipPath)
            canvas.style.clipPath = clipPath;
        if ((previous?.hidden ?? canvas.hidden) !== hidden)
            canvas.hidden = hidden;
        this.styles.set(canvas, { position, clipPath, hidden });
    }
    schedule() {
        if (!this.enabled || this.disposed || this.running !== undefined || this.scheduled !== 0)
            return;
        if (this.order.every(index => this.canvases.has(index)))
            return;
        this.scheduled = requestAnimationFrame(() => {
            this.scheduled = 0;
            this.start();
        });
    }
    start() {
        this.running = this.paint().finally(() => { this.running = undefined; this.schedule(); });
    }
    async paint() {
        const epoch = this.epoch;
        const index = this.order.find(index => !this.canvases.has(index));
        if (index === undefined || !this.enabled || this.disposed)
            return;
        const page = this.pages[index], size = this.sizes[index];
        try {
            const pixels = await this.load(page, size.width, size.height);
            if (this.disposed)
                return;
            if (pixels.width !== size.width || pixels.height !== size.height || !(pixels.rgba instanceof Uint8Array)
                || pixels.rgba.byteLength !== pixels.width * pixels.height * 4)
                throw new Error('Invalid Office page response.');
            const canvas = this.layer.ownerDocument.createElement('canvas');
            canvas.width = pixels.width;
            canvas.height = pixels.height;
            const context = canvas.getContext('2d');
            if (context === null)
                throw new Error('Office page preview canvas is unavailable.');
            const image = context.createImageData(pixels.width, pixels.height);
            image.data.set(pixels.rgba);
            context.putImageData(image, 0, 0);
            canvas.dataset.officePagePreview = String(index);
            this.position(canvas, page);
            this.canvases.set(index, canvas);
            this.layer.append(canvas);
            this.ready(index);
        }
        catch (error) {
            if (!this.disposed && epoch === this.epoch) {
                this.enabled = false;
                this.failure(error);
            }
        }
    }
    content(displayed, visible) {
        let hole;
        if (displayed !== undefined) {
            const x = Math.max(displayed.x, visible.x), y = Math.max(displayed.y, visible.y);
            hole = { x, y, width: Math.max(0, Math.min(displayed.x + displayed.width, visible.x + visible.width) - x),
                height: Math.max(0, Math.min(displayed.y + displayed.height, visible.y + visible.height) - y) };
        }
        if (this.hole?.x === hole?.x && this.hole?.y === hole?.y
            && this.hole?.width === hole?.width && this.hole?.height === hole?.height)
            return;
        this.hole = hole;
        for (const [index, canvas] of this.canvases) {
            const page = this.pages[index];
            this.position(canvas, page);
        }
    }
    pause() {
        this.epoch++;
        this.enabled = false;
        cancelAnimationFrame(this.scheduled);
        this.scheduled = 0;
        return this.running ?? Promise.resolve();
    }
    dispose() {
        this.disposed = true;
        const stopped = this.pause();
        for (const canvas of this.canvases.values()) {
            canvas.remove();
            canvas.width = 0;
            canvas.height = 0;
        }
        this.canvases.clear();
        return stopped;
    }
}
