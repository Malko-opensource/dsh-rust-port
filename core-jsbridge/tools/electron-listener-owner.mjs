// A preload owns one existing event source. A Promise-based carrier must await
// ready() before publishing a synchronous subscription API to its renderer.
// Register supplies payload arguments only. The WebView event stays private.
export function createListenerOwner(register, lifetime) {
  const callbacks = new Set();
  let active = !lifetime?.aborted;
  let opening;
  let admission;
  let remove;
  let closing;

  function publish(...payload) {
    if (!active) return;
    // EventEmitter snapshots its listeners before invoking the first one.
    for (const fn of [...callbacks]) {
      if (!active) break;
      fn(...payload);
    }
  }

  function subscribe(listener) {
    if (!active) return () => {};
    // Repeated subscriptions of the same public function are independent.
    const receive = (...payload) => listener(...payload);
    callbacks.add(receive);
    return () => { callbacks.delete(receive); };
  }

  function ready() {
    if (!active) return Promise.reject(new Error('Preload event owner closed'));
    if (opening) return admission;
    let resolve, reject;
    const pending = new Promise((yes, no) => { resolve = yes; reject = no; });
    opening = pending;
    admission = pending.then(() => {
      if (!active) throw new Error('Preload event owner closed');
    });
    const readyResult = admission;
    function failed(error) {
      if (active && opening === pending) opening = undefined;
      reject(error);
    }
    function acquired(dispose) {
      if (typeof dispose !== 'function') {
        failed(new TypeError('Event source returned no disposer'));
        return;
      }
      remove = dispose;
      resolve();
    }
    try {
      const result = register(publish);
      if (typeof result === 'function') acquired(result);
      else Promise.resolve(result).then(acquired, failed);
    } catch (error) { failed(error); }
    return readyResult;
  }

  function close() {
    if (closing) return closing;
    active = false;
    callbacks.clear();
    lifetime?.removeEventListener('abort', revoke);
    // Even a synchronous reentry into close() from register() joins the same
    // acquisition. Failed registrations have no native handle to release.
    closing = Promise.resolve(opening).then(() => {
      const dispose = remove;
      remove = undefined;
      if (dispose) return dispose();
    }, () => {});
    return closing;
  }
  function revoke() {
    // The owner can await close() to observe an unlisten failure after abort.
    void close().catch(() => {});
  }
  if (active) lifetime?.addEventListener('abort', revoke, {once:true});
  return {subscribe, ready, close};
}

// For a carrier that allocates one subscription per call, disposal invalidates
// the callback synchronously and releases a pending native handle upon arrival.
// The caller owns readiness before exposing a source-synchronous subscription.
export function beginListenerRegistration(register, listener, lifetime) {
  const owner = createListenerOwner(register, lifetime);
  const detach = owner.subscribe(listener);
  const ready = owner.ready();
  function close() {
    detach();
    return owner.close();
  }
  return {
    ready,
    close,
    dispose() { void close().catch(() => {}); },
  };
}
