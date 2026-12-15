import {applyIndexInjections} from './client-modules/packages/client/web/src/apply-injections.js';

export function ownGlobal(target, name, install) {
  const previous = Object.getOwnPropertyDescriptor(target,name);
  install();
  const value = target[name];
  return () => {
    if (!Object.is(target[name],value)) return;
    if (previous) Object.defineProperty(target,name,previous);
    else delete target[name];
  };
}

export function releaseRows(releases) {
  const errors = [];
  for (const release of releases.splice(0).reverse()) {
    try { release(); } catch (error) { errors.push(error); }
  }
  if (errors.length) throw new AggregateError(errors,'web boot: injection cleanup failed');
}

// The shared interpreter owns ordering, element placement, and unknown-row errors.
// Capture the row's synchronous DOM writes before waiting for any other task.
export async function applyPageInjections(rows, loadScript) {
  const releases = [];
  try {
    for (const row of rows) {
      loadScript?.signal?.throwIfAborted();
      if (row.kind === 'global') {
        let applying;
        releases.push(ownGlobal(globalThis,row.name,() => {
          applying = applyIndexInjections([row],loadScript);
        }));
        await applying;
      } else if (['html','style','script'].includes(row.kind)) {
        const parent = row.kind === 'style' || row.placement === 'head' ? document.head : document.body;
        const before = parent.lastChild;
        const applying = applyIndexInjections([row],loadScript);
        const added = [];
        for (let node = before ? before.nextSibling : parent.firstChild; node; node = node.nextSibling) added.push(node);
        releases.push(() => { for (const node of added) if (node.parentNode === parent) node.remove(); });
        await applying;
      } else {
        await applyIndexInjections([row],loadScript);
      }
    }
    return () => releaseRows(releases);
  } catch (error) {
    releaseRows(releases);
    throw error;
  }
}

export function loadPageScript(src, scope) {
  const {signal} = scope;
  return new Promise((resolve,reject) => {
    signal.throwIfAborted();
    const script = document.createElement('script');
    function finish(callback,value) {
      signal.removeEventListener('abort',abort);
      script.onload = script.onerror = null;
      if (callback === resolve) scope.own(() => script.remove());
      else script.remove();
      callback(value);
    }
    const abort = () => finish(reject,signal.reason);
    script.src = src;
    script.onload = () => finish(resolve);
    script.onerror = () => finish(reject,new Error('desktop web: failed to load '+src));
    signal.addEventListener('abort',abort,{once:true});
    document.head.append(script);
  });
}
