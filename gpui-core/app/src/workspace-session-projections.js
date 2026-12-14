import { ProjectionValueStore } from './session-projection-store.js';

export class WorkspaceSessionProjections {
  #stores = new Map();
  #list;

  acceptList(list) {
    this.#list = list;
    const visible = new Set(list.items.map(row => row.sessionId));
    for (const id of this.#stores.keys()) if (!visible.has(id)) this.#stores.delete(id);
    for (const {sessionId, projections} of list.items) {
      let store = this.#stores.get(sessionId);
      if (!store) {
        store = new ProjectionValueStore();
        this.#stores.set(sessionId, store);
      }
      if (projections?.kind === 'cached') store.applyCached(projections.values);
      if (projections?.kind === 'sequenced') {
        for (const [key,value] of Object.entries(projections.values)) store.apply(key,value,projections.asOfSeq);
      }
    }
    return this.#snapshot();
  }

  acceptOpening(id, baseline) {
    this.#stores.get(id)?.seed(baseline);
    return this.#snapshot();
  }

  #snapshot() {
    const list = this.#list;
    if (!list) return null;
    const items = list.items.map(row => {
      const projectionValues = this.#stores.get(row.sessionId).values();
      const metadata = projectionValues.sessionListMetadata;
      return {...row, projectionValues, blank:row.blank && metadata?.blank !== false,
        updatedAt:Math.max(row.updatedAt,metadata?.lastPromptAt ?? 0)};
    });
    const byId = new Map(items.map(row => [row.sessionId,row]));
    const orderSummaries = list.orderSummaries.map(row => {
      const observed = byId.get(row.id);
      return observed ? {...row, blank:observed.blank, updatedAt:observed.updatedAt} : row;
    });
    return {...list, items, orderSummaries};
  }
}

