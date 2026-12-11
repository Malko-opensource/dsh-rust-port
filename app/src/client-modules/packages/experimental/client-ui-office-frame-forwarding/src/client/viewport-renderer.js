import { MAX_OFFICE_PIXEL_DIMENSION } from "../render-limits.js";
const PRESENTATION_FAILURE_LIMIT = 4;
const PRESENTATION_FAILURE_WINDOW_MS = 10_000;
const PRESENTATION_RETRY_BASE_MS = 250;
function visibleArea(demand) {
    const { view, document } = demand;
    const x = Math.max(0, Math.min(document.width - 1, view.x)), y = Math.max(0, Math.min(document.height - 1, view.y));
    return { x, y, width: Math.max(1, Math.min(document.width, view.x + demand.width / view.scale) - x),
        height: Math.max(1, Math.min(document.height, view.y + demand.height / view.scale) - y) };
}
export function renderWindow(demand, overscan) {
    const visible = visibleArea(demand);
    const deviceScale = Math.min(demand.deviceScale, MAX_OFFICE_PIXEL_DIMENSION / (Math.ceil(visible.width) * demand.view.scale), MAX_OFFICE_PIXEL_DIMENSION / (Math.ceil(visible.height) * demand.view.scale));
    const density = deviceScale * demand.view.scale;
    const marginX = Math.max(0, Math.min(visible.width * overscan, (MAX_OFFICE_PIXEL_DIMENSION / density - Math.ceil(visible.width)) / 2));
    const marginY = Math.max(0, Math.min(visible.height * overscan, (MAX_OFFICE_PIXEL_DIMENSION / density - Math.ceil(visible.height)) / 2));
    const x = Math.max(0, Math.floor(visible.x - marginX)), y = Math.max(0, Math.floor(visible.y - marginY));
    const window = { x, y,
        width: Math.max(1, Math.min(Math.ceil(demand.document.width), Math.ceil(visible.x + visible.width + marginX)) - x),
        height: Math.max(1, Math.min(Math.ceil(demand.document.height), Math.ceil(visible.y + visible.height + marginY)) - y) };
    return { window, deviceScale, marginX, marginY,
        pixelWidth: Math.min(MAX_OFFICE_PIXEL_DIMENSION, Math.max(1, Math.round(window.width * density))),
        pixelHeight: Math.min(MAX_OFFICE_PIXEL_DIMENSION, Math.max(1, Math.round(window.height * density))) };
}
function intersects(a, b) {
    return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
}
export class ViewportRenderer {
    settings;
    timeoutMs;
    owner;
    demand;
    requested;
    displayed;
    paintedGeneration;
    dirty = 1;
    painted = 0;
    enabled = true;
    stopped = false;
    running;
    settle;
    retryTimer;
    creditFailures = 0;
    presentationFailures;
    presentationRetry;
    constructor(settings, timeoutMs, owner) {
        this.settings = settings;
        this.timeoutMs = timeoutMs;
        this.owner = owner;
    }
    update(demand) {
        if (this.stopped)
            return;
        this.owner.setView(demand.view);
        if (this.demand !== undefined && this.demand.view.scale !== demand.view.scale) {
            clearTimeout(this.settle);
            this.settle = setTimeout(() => { this.settle = undefined; this.kick(); }, this.settings.zoomSettleMs);
        }
        this.demand = demand;
        this.kick();
    }
    enable(enabled) { this.enabled = enabled; this.kick(); }
    viewportChanged() { this.kick(); }
    content(window) { this.displayed = window; }
    presented() { this.presentationFailures = undefined; }
    presentationFailed(error) {
        if (this.stopped)
            return;
        const now = performance.now(), previous = this.presentationFailures;
        const count = previous === undefined || now - previous.at > PRESENTATION_FAILURE_WINDOW_MS ? 1 : previous.count + 1;
        this.presentationFailures = { count, at: now };
        if (count === 1) {
            clearTimeout(this.presentationRetry);
            this.presentationRetry = undefined;
            this.invalidate();
            return;
        }
        if (count >= PRESENTATION_FAILURE_LIMIT) {
            clearTimeout(this.presentationRetry);
            this.presentationRetry = undefined;
            if (count > PRESENTATION_FAILURE_LIMIT)
                return;
            this.enabled = false;
            this.owner.failure(error);
            return;
        }
        this.presentationRetry ??= setTimeout(() => {
            this.presentationRetry = undefined;
            this.invalidate();
        }, PRESENTATION_RETRY_BASE_MS * 2 ** (count - 2));
    }
    invalidate(area) {
        if (area !== undefined
            && ![this.displayed, this.requested?.plan.window].some(window => window !== undefined && intersects(window, area)))
            return;
        this.dirty++;
        this.kick();
    }
    needsWindow(demand) {
        const requested = this.requested;
        if (requested === undefined || requested.part !== demand.part || requested.scale !== demand.view.scale
            || requested.dpr !== demand.deviceScale)
            return true;
        const { window: w, marginX, marginY } = requested.plan, v = visibleArea(demand), h = this.settings.reanchorHysteresis;
        return v.x < (w.x === 0 ? 0 : w.x + marginX * h)
            || v.y < (w.y === 0 ? 0 : w.y + marginY * h)
            || v.x + v.width > (w.x + w.width >= demand.document.width ? demand.document.width : w.x + w.width - marginX * h)
            || v.y + v.height > (w.y + w.height >= demand.document.height ? demand.document.height : w.y + w.height - marginY * h);
    }
    active() {
        return !this.stopped && this.enabled && this.demand?.visible === true && this.owner.viewport()?.visible === true;
    }
    canPaint() {
        return this.active() && this.settle === undefined && this.retryTimer === undefined;
    }
    clearRetry() {
        clearTimeout(this.retryTimer);
        this.retryTimer = undefined;
        this.creditFailures = 0;
        this.owner.waiting(false);
    }
    needed() {
        return this.demand !== undefined && (this.needsWindow(this.demand) || this.painted !== this.dirty
            || this.paintedGeneration !== this.owner.viewport()?.version);
    }
    kick() {
        if (!this.active()) {
            this.clearRetry();
            return;
        }
        if (this.running !== undefined || !this.canPaint() || !this.needed())
            return;
        this.running = this.paint().finally(() => { this.running = undefined; this.kick(); });
    }
    async paint() {
        try {
            await this.owner.ready();
            const demand = this.demand, requested = this.requested;
            if (!this.canPaint() || demand === undefined)
                return;
            const plan = requested === undefined || this.needsWindow(demand)
                ? renderWindow(demand, this.settings.overscanViewports) : requested.plan;
            await this.owner.setWindow(plan.window);
            this.requested = { plan, part: demand.part, scale: demand.view.scale, dpr: demand.deviceScale };
            if (!this.canPaint())
                return;
            await this.owner.ready();
            if (!this.canPaint())
                return;
            const generation = this.owner.viewport().version, dirty = this.dirty;
            await this.owner.paint({ ...plan.window, part: demand.part, pixelWidth: plan.pixelWidth, pixelHeight: plan.pixelHeight }, generation);
            this.painted = dirty;
            this.paintedGeneration = generation;
            this.creditFailures = 0;
            this.owner.waiting(false);
        }
        catch (error) {
            if (!this.active())
                return;
            const retry = this.owner.retry(error);
            if (retry === undefined) {
                this.enabled = false;
                this.owner.failure(error);
                return;
            }
            this.dirty++;
            if (retry === 'credit') {
                this.owner.waiting(true);
                if (++this.creditFailures >= this.settings.creditRetryLimit) {
                    this.creditFailures = 0;
                    try {
                        await this.owner.rebuild();
                    }
                    catch (failure) {
                        if (!this.stopped) {
                            this.enabled = false;
                            this.owner.failure(failure);
                        }
                        return;
                    }
                }
            }
            if (!this.active())
                return;
            const delay = retry === 'stale' ? Math.max(1, this.settings.zoomSettleMs)
                : Math.min(this.timeoutMs, Math.max(1, this.settings.zoomSettleMs) * 2 ** Math.min(20, this.creditFailures));
            this.retryTimer = setTimeout(() => { this.retryTimer = undefined; this.kick(); }, delay);
        }
    }
    stop() {
        this.stopped = true;
        clearTimeout(this.settle);
        clearTimeout(this.presentationRetry);
        this.clearRetry();
        return this.running ?? Promise.resolve();
    }
}
