import { notifySubscribers } from './ported/packages/client/modules/src/client/notify.ts';

// Presentation records remain addressable for the lifetime of their owner.
// A release from a previous registration cannot remove its replacement.
export class RendererModules {
  #records = new Map();
  #listeners = new Set();

  #loader;

  constructor(loader) { this.#loader = loader; }

  *activeRecords() {
    const loadedStyles = new Set();
    if (this.#loader) {
      for (const record of this.#loader.activeRecords()) {
        if (record.meta) loadedStyles.add(record.id);
        yield record;
      }
    }
    for (const record of this.#records.keys()) {
      if (!loadedStyles.has(record.id)) yield record;
    }
  }
  resolveAsset(reference) { return this.#loader ? this.#loader.resolveAsset(reference) : reference; }

  subscribeModules(listener) {
    const stop = this.#loader?.subscribeModules(listener);
    this.#listeners.add(listener);
    return () => { this.#listeners.delete(listener); stop?.(); };
  }

  register(record) {
    const count = this.#records.get(record) ?? 0;
    this.#records.set(record,count + 1);
    if (!count) notifySubscribers(this.#listeners, 'modules');
    let active = true;
    return () => {
      if (!active) return;
      active = false;
      const remaining = this.#records.get(record) - 1;
      if (remaining) this.#records.set(record,remaining);
      else {
        this.#records.delete(record);
        notifySubscribers(this.#listeners, 'modules');
      }
    };
  }
}
