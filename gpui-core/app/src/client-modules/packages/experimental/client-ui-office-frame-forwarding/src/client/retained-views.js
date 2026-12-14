export class RetainedOfficeViews {
    onError;
    held = new Map();
    listeners = new Set();
    current = [];
    nextKey = 0;
    disposed = false;
    constructor(onError = console.error) {
        this.onError = onError;
    }
    getSnapshot = () => this.current;
    subscribe = (listener) => {
        this.listeners.add(listener);
        return () => { this.listeners.delete(listener); };
    };
    notify() {
        this.current = [...this.held.values()].map(({ view }) => view);
        for (const listener of this.listeners) {
            try {
                listener();
            }
            catch (error) {
                this.onError(error);
            }
        }
    }
    attach(signal, mount, props) {
        if (signal.aborted || this.disposed)
            return () => { };
        let entry = this.held.get(signal);
        if (entry === undefined) {
            const target = mount.ownerDocument.createElement('div');
            target.style.cssText = 'height:100%;min-height:0';
            const abort = () => {
                this.held.delete(signal);
                target.remove();
                this.notify();
            };
            entry = { view: { key: ++this.nextKey, target, props, attached: true }, abort };
            this.held.set(signal, entry);
            signal.addEventListener('abort', abort, { once: true });
        }
        else
            entry.view = { ...entry.view, props, attached: true };
        mount.append(entry.view.target);
        const viewport = entry.view.target.querySelector('[data-office-viewport]');
        if (viewport !== null && entry.scroll !== undefined) {
            viewport.scrollLeft = entry.scroll.left;
            viewport.scrollTop = entry.scroll.top;
        }
        this.notify();
        const owned = entry;
        return () => {
            if (this.held.get(signal) !== owned || owned.view.target.parentElement !== mount)
                return;
            const viewport = owned.view.target.querySelector('[data-office-viewport]');
            if (viewport !== null)
                owned.scroll = { left: viewport.scrollLeft, top: viewport.scrollTop };
            owned.view.target.remove();
            owned.view = { ...owned.view, attached: false };
            this.notify();
        };
    }
    update(signal, props) {
        const entry = this.held.get(signal);
        if (entry === undefined || (Object.keys(entry.view.props).length === Object.keys(props).length
            && Object.keys(props).every(key => entry.view.props[key] === props[key])))
            return;
        entry.view = { ...entry.view, props };
        this.notify();
    }
    dispose() {
        if (this.disposed)
            return;
        this.disposed = true;
        for (const [signal, { view, abort }] of this.held) {
            signal.removeEventListener('abort', abort);
            view.target.remove();
        }
        this.held.clear();
        this.notify();
    }
}
