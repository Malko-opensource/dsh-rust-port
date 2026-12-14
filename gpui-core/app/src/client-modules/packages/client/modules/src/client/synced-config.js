import { notifySubscribers } from "../../../../../../ported/packages/client/modules/src/client/notify.ts";
class SyncedConfigReference {
    #value;
    #listeners = new Set();
    constructor(value, attach) {
        this.#value = value;
        attach({
            set: (next) => { this.#value = next; },
            notify: () => { notifySubscribers(this.#listeners, 'synced configuration'); },
        });
    }
    get = () => this.#value;
    getSnapshot = () => this.#value;
    subscribe = (listener) => {
        this.#listeners.add(listener);
        return () => { this.#listeners.delete(listener); };
    };
}
function sameJson(left, right) {
    if (left === right)
        return true;
    if (typeof left !== 'object' || typeof right !== 'object' || left === null || right === null)
        return false;
    if (Array.isArray(left) !== Array.isArray(right))
        return false;
    const leftKeys = Object.keys(left);
    return leftKeys.length === Object.keys(right).length
        && leftKeys.every(key => Object.hasOwn(right, key) && sameJson(Reflect.get(left, key), Reflect.get(right, key)));
}
function freeze(value) {
    if (value !== null && typeof value === 'object') {
        for (const child of Object.values(value))
            freeze(child);
        Object.freeze(value);
    }
    return value;
}
class SyncedConfigActivation {
    values;
    ports = new Map();
    refs = new Map();
    config;
    constructor(values) {
        this.values = values;
        this.config = new Proxy({}, {
            set: () => false,
            defineProperty: () => false,
            deleteProperty: () => false,
            get: (_target, property) => typeof property === 'string' ? this.ref(property) : undefined,
            has: (_target, property) => typeof property === 'string' && Object.hasOwn(this.values, property),
            ownKeys: () => Object.keys(this.values),
            getOwnPropertyDescriptor: (_target, property) => typeof property === 'string' && Object.hasOwn(this.values, property)
                ? { configurable: true, enumerable: true, value: this.ref(property) }
                : undefined,
        });
    }
    write(values) {
        const previous = this.values;
        const changed = [...new Set([...Object.keys(previous), ...Object.keys(values)])]
            .filter(field => !sameJson(previous[field], values[field]));
        if (changed.length === 0)
            return;
        this.values = values;
        const ports = changed.flatMap((field) => {
            const port = this.ports.get(field);
            return port === undefined ? [] : [{ port, value: values[field] }];
        });
        for (const { port, value } of ports)
            port.set(value);
        for (const { port } of ports)
            port.notify();
    }
    ref(field) {
        let ref = this.refs.get(field);
        if (ref === undefined) {
            ref = new SyncedConfigReference(this.values[field], (port) => { this.ports.set(field, port); });
            this.refs.set(field, ref);
        }
        return ref;
    }
}
export class SyncedConfigEntry {
    values;
    current;
    constructor(values) {
        this.values = freeze(structuredClone(values));
    }
    get empty() {
        return Object.keys(this.values).length === 0;
    }
    get config() {
        return this.current?.config;
    }
    activate() {
        this.current = new SyncedConfigActivation(this.values);
        return this.current.config;
    }
    release(config) {
        if (config === undefined || this.current?.config === config)
            this.current = undefined;
    }
    update(values) {
        this.values = freeze(structuredClone(values));
        this.current?.write(this.values);
    }
}
