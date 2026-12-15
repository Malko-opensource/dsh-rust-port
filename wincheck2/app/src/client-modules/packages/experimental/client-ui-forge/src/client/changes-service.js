import { changesAddress, parseChangesAddress } from "./changes-address.js";
function positionOf(entry) {
    return entry.order ?? 0;
}
class OrderedEntries {
    what;
    entries = [];
    listeners = new Set();
    constructor(what) {
        this.what = what;
    }
    getSnapshot = () => this.entries;
    subscribe = (listener) => {
        this.listeners.add(listener);
        return () => { this.listeners.delete(listener); };
    };
    add(entry) {
        if (this.entries.some(item => item.id === entry.id))
            throw new Error(`forge-panel: a ${this.what} "${entry.id}" is already registered`);
        this.publish([...this.entries, entry].sort((a, b) => positionOf(a) - positionOf(b)));
        return () => { this.publish(this.entries.filter(item => item !== entry)); };
    }
    publish(next) {
        if (next.length === this.entries.length && next.every((item, index) => item === this.entries[index]))
            return;
        this.entries = next;
        for (const listener of [...this.listeners])
            listener();
    }
}
export class ForgeChangesService {
    sidebar;
    extensions;
    kinds;
    lenses;
    annotationSources;
    lensEntries = new OrderedEntries('lens description');
    sourceEntries = new OrderedEntries('annotation source');
    constructor(sidebar, extensions, kinds) {
        this.sidebar = sidebar;
        this.extensions = extensions;
        this.kinds = kinds;
        this.lenses = this.lensEntries;
        this.annotationSources = this.sourceEntries;
    }
    address(target) {
        return changesAddress(target);
    }
    parse(address) {
        return parseChangesAddress(address);
    }
    open(target, params) {
        if (this.sidebar.mounted() !== target.sessionId) {
            throw new Error(`forge-panel: Session ${target.sessionId} is not the Session the sidebar shows`);
        }
        this.sidebar.openResource(changesAddress(target), params);
    }
    describeLens(description) {
        return this.lensEntries.add(description);
    }
    registerAnnotations(source) {
        return this.sourceEntries.add(source);
    }
}
