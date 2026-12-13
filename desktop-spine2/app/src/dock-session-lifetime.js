export class DockSessionLifetime {
    tabs = new Map();
    mounts = 0;
    retired = false;
    disposed = false;
    constructor(onTabRelease, onDispose, releaseScope) { Object.assign(this, { onTabRelease, onDispose, releaseScope }); }
    get hasRetainedTabs() {
        return this.tabs.size > 0;
    }
    retainTab = (tabId, signal) => {
        if (signal.aborted || this.disposed)
            return () => { };
        this.tabs.set(tabId, (this.tabs.get(tabId) ?? 0) + 1);
        let held = true;
        const release = () => {
            if (!held)
                return;
            held = false;
            signal.removeEventListener('abort', release);
            const count = this.tabs.get(tabId);
            if (count === 1)
                this.tabs.delete(tabId);
            else
                this.tabs.set(tabId, count - 1);
            this.onTabRelease(this);
        };
        signal.addEventListener('abort', release, { once: true });
        return release;
    };
    mount() {
        this.mounts += 1;
        return () => {
            this.mounts -= 1;
            if (this.retired && this.mounts === 0)
                this.dispose();
        };
    }
    retire() {
        this.retired = true;
        if (this.mounts === 0)
            this.dispose();
    }
    dispose() {
        if (this.disposed)
            return;
        this.disposed = true;
        this.retired = true;
        this.onDispose(this);
        this.releaseScope();
    }
}
