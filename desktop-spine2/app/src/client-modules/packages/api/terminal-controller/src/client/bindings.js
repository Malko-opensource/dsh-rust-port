const PREFIX = 'dsh.terminal.binding.v1.';
export class TerminalBindings {
    memory = new Map();
    get(sessionId, contentId) {
        const key = this.key(sessionId, contentId);
        const known = this.memory.get(key);
        if (known !== undefined)
            return known;
        if (typeof localStorage === 'undefined')
            return undefined;
        try {
            const raw = localStorage.getItem(key);
            if (raw === null)
                return undefined;
            const value = JSON.parse(raw);
            if (typeof value !== 'string' || !/^[\w-]{1,128}$/u.test(value))
                return undefined;
            this.memory.set(key, value);
            return value;
        }
        catch (_storageUnavailable) {
            return undefined;
        }
    }
    set(sessionId, contentId, id) {
        const key = this.key(sessionId, contentId);
        this.memory.set(key, id);
        if (typeof localStorage === 'undefined')
            return;
        try {
            localStorage.setItem(key, JSON.stringify(id));
        }
        catch (error) {
            console.error('Terminal binding persistence failed:', error);
        }
    }
    delete(sessionId, contentId) {
        const key = this.key(sessionId, contentId);
        this.memory.delete(key);
        if (typeof localStorage === 'undefined')
            return;
        try {
            localStorage.removeItem(key);
        }
        catch (error) {
            console.error('Terminal binding cleanup failed:', error);
        }
    }
    clear() { this.memory.clear(); }
    key(sessionId, contentId) { return PREFIX + JSON.stringify([sessionId, contentId]); }
}
