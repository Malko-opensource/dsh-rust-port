import { randomUUID } from "../../../../../../../ported/packages/util/crypto/src/browser-base64.js";
import { inspectorId } from "../identity.js";
const REGISTRIES_SYMBOL = 'dsh.inspector.realm-object-registries';
const MAX_FIBER_WRAPPER_DEPTH = 8;
export const IDENTIFY_REALM_OBJECT_FUNCTION = `function () {
  const table = globalThis[Symbol.for(${JSON.stringify(REGISTRIES_SYMBOL)})]
  if (!(table instanceof Map)) return undefined
  for (const registry of table.values()) {
    const reference = registry.identify(this)
    if (reference !== undefined) return reference
  }
  return undefined
}`;
export class RealmObjectRegistry {
    id = inspectorId(randomUUID(), 'registryId');
    known = new WeakMap();
    retained = new Map();
    nextHandle = 1;
    disposed = false;
    constructor() {
        registries().set(this.id, this);
    }
    begin() {
        if (this.disposed)
            throw new Error('inspector: realm object registry is disposed');
        return new RealmObjectGeneration(this);
    }
    resolve(handle) {
        return this.retained.get(handle);
    }
    identify(value) {
        if ((typeof value !== 'object' || value === null) && typeof value !== 'function')
            return undefined;
        let candidate = value;
        for (let depth = 0; candidate !== null && depth <= MAX_FIBER_WRAPPER_DEPTH; depth++) {
            const handle = this.known.get(candidate);
            if (handle !== undefined && this.retained.get(handle) === candidate)
                return { registryId: this.id, handle };
            try {
                const keys = Reflect.ownKeys(candidate);
                if (keys.length !== 1 || keys[0] !== 'then')
                    return undefined;
                candidate = Object.getPrototypeOf(candidate);
            }
            catch {
                return undefined;
            }
        }
        return undefined;
    }
    close() {
        if (this.disposed)
            return;
        this.disposed = true;
        registries().delete(this.id);
        this.retained.clear();
    }
    retain(value, next) {
        let handle = this.known.get(value);
        if (handle === undefined) {
            handle = inspectorId(`object-${String(this.nextHandle++)}`, 'objectHandle');
            this.known.set(value, handle);
        }
        next.set(handle, value);
        return { registryId: this.id, handle };
    }
    commit(next) {
        this.retained = next;
    }
}
export class RealmObjectGeneration {
    owner;
    retained = new Map();
    committed = false;
    constructor(owner) {
        this.owner = owner;
    }
    retain(value) {
        if (this.committed)
            throw new Error('inspector: realm object generation is already committed');
        return this.owner.retain(value, this.retained);
    }
    release(handle) {
        if (this.committed)
            throw new Error('inspector: realm object generation is already committed');
        this.retained.delete(handle);
    }
    commit() {
        if (this.committed)
            return;
        this.committed = true;
        this.owner.commit(this.retained);
    }
}
export function realmObjectExpression(reference) {
    return `globalThis[Symbol.for(${JSON.stringify(REGISTRIES_SYMBOL)})]?.get(${JSON.stringify(reference.registryId)})?.resolve(${JSON.stringify(reference.handle)})`;
}
export function identifyRealmObject(value) {
    for (const registry of registries().values()) {
        const reference = registry.identify(value);
        if (reference !== undefined)
            return reference;
    }
    return undefined;
}
function registries() {
    const key = Symbol.for(REGISTRIES_SYMBOL);
    const existing = Reflect.get(globalThis, key);
    if (existing instanceof Map)
        return existing;
    const value = new Map();
    Reflect.set(globalThis, key, value);
    return value;
}
