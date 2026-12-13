import { createSubscriber } from 'svelte/reactivity';

// Svelte tracks one subscription per observable and releases it on last read.
const watchers = new WeakMap();
export function snapshot(source) {
  if (!source) return undefined;
  let watch = watchers.get(source);
  if (!watch) {
    watch = createSubscriber(notify => source.subscribe(notify));
    watchers.set(source, watch);
  }
  watch();
  return source.getSnapshot();
}

export function bindSnapshotSelector(source) {
  const selections = new WeakMap();
  return (select, equal = Object.is) => {
    const current = snapshot(source);
    let comparators = selections.get(select);
    if (!comparators) selections.set(select, comparators = new WeakMap());
    const prior = comparators.get(equal);
    if (prior && Object.is(prior.source, current)) return prior.value;
    const next = select(current);
    const value = prior && equal(prior.value,next) ? prior.value : next;
    comparators.set(equal,{source:current,value});
    return value;
  };
}
