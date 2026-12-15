// React <-> Svelte bridges for running the original client-ui-office-frame-forwarding specs against the Svelte ports: the
// specs render with the original React and @testing-library/react, and the swapped modules (vi.mock) hand them these
// bridges instead of the original components and hooks.
//
// - svelteInReact: a React component that mounts a Svelte port in a `display: contents` host and updates its props on
//   every React render. A `useX` prop that takes a selector (an observable hook) is called in the bridge's render with
//   the identity selector and handed to Svelte as a reactive accessor of that value; a `useX` prop without parameters
//   (the specs' plain tab info and resource accessors) is handed as an accessor that calls it again after every React
//   commit, as a React child calling it on each render would see.
// - hookInReact: a React hook that runs a rune module (create...) in an effect root and re-renders when its result
//   changes; each React render reads the result after flushing, as React's render computes it.
// - reactInSvelte: a Svelte component rendering a React component (a spec's own stand-in) in its own root.
// - testingLibrary: @testing-library/react whose act and fireEvent also flush Svelte inside the act, so the specs'
//   synchronous assertions after an event see the Svelte update, as they see React's.
import { flushSync, mount, unmount, untrack } from 'svelte';
import { react } from './parity.js';
import ReactHost from './ReactHost.svelte';

/** Advances after every React commit of a bridge, so plain accessors are read again. */
let commits = $state(0);
const selectorHook = (key, value) => /^use[A-Z]/.test(key) && typeof value === 'function' && value.length > 0 && !value[READY];
const plainHook = (key, value) => /^use[A-Z]/.test(key) && typeof value === 'function' && value.length === 0 && !value[READY];
const READY = Symbol('svelte-ready hook');
/** Mark a `useX` prop the bridge hands to Svelte as it is: a function a React wrapper made from values it read in render. */
export const svelteReady = fn => Object.assign(fn, { [READY]: true });

function bridgeState() {
  let values = $state.raw({});
  let hooks = $state.raw({});
  const accessors = new Map();
  const accessor = (key) => {
    if (!accessors.has(key)) accessors.set(key, (select) => {
      const fn = values[key];
      let value;
      if (selectorHook(key, fn)) value = hooks[key];
      else { void commits; value = untrack(() => fn()); }
      return select ? select(value) : value;
    });
    return accessors.get(key);
  };
  const read = (key) => {
    const value = values[key];
    return typeof key === 'string' && (selectorHook(key, value) || plainHook(key, value)) ? accessor(key) : value;
  };
  const props = new Proxy({}, {
    get: (_, key) => read(key),
    has: (_, key) => key in values,
    ownKeys: () => Reflect.ownKeys(values),
    getOwnPropertyDescriptor: (_, key) => key in values ? { enumerable: true, configurable: true, value: read(key) } : undefined,
  });
  // Only the enumerable props: React's development `key` and `ref` getters on props warn when read.
  return { props, set(next, hookValues) { values = { ...next }; hooks = hookValues; } };
}

/**
 * A React component rendering a Svelte component.
 * @param Component - the Svelte port.
 * @param name - the React display name (the original component's).
 */
export async function svelteInReact(Component, name) {
  const { React } = await react();
  function Bridge(reactProps) {
    const host = React.useRef(null);
    const state = React.useRef(null);
    const hookValues = {};
    for (const [key, value] of Object.entries(reactProps)) if (selectorHook(key, value)) hookValues[key] = value(x => x);
    if (state.current === null) state.current = bridgeState();
    state.current.set(reactProps, hookValues);
    // The port's nodes go before an empty <template> marker, as siblings of the React nodes around it, so the DOM has no
    // wrapper element of the bridge that a spec walking parents and children would meet.
    React.useLayoutEffect(() => {
      const instance = mount(Component, { target: host.current.parentNode, anchor: host.current, props: state.current.props });
      flushSync();
      return () => { void unmount(instance); };
    }, []);
    React.useLayoutEffect(() => { commits += 1; flushSync(); });
    return React.createElement('template', { ref: host, 'data-svelte-port': name });
  }
  Object.defineProperty(Bridge, 'name', { value: name });
  return Bridge;
}

function hookRun(start, initial, changed) {
  let args = $state.raw(initial);
  let result, quiet = true;
  const dispose = $effect.root(() => {
    result = start(() => args);
    $effect.pre(() => {
      void result.current;
      if (!quiet) untrack(changed);
    });
  });
  flushSync();
  quiet = false;
  return {
    set(next) { args = next; },
    read() {
      quiet = true;
      try { flushSync(); } finally { quiet = false; }
      return result.current;
    },
    dispose,
  };
}

/**
 * A React hook running a rune module.
 * @param start - (args) => the module's {current} result; `args()` reads the hook's latest arguments reactively.
 * @param adapt - (result, args, React) => the value the original hook returns.
 */
export async function hookInReact(start, adapt = value => value) {
  const { React } = await react();
  return function useBridge(...args) {
    const [, force] = React.useReducer(count => count + 1, 0);
    const run = React.useRef(null);
    if (run.current === null) run.current = hookRun(start, args, () => { force(); });
    else run.current.set(args);
    React.useLayoutEffect(() => () => { run.current.dispose(); }, []);
    return adapt(run.current.read(), args, React);
  };
}

/** An interaction context whose properties read the hook's latest context argument. */
export function liveContext(args) {
  const keys = ['documentType', 't', 'request', 'send', 'inputQueue', 'busy', 'action', 'failAction', 'renderFailure',
    'playing', 'settling', 'playbackTransition', 'contentView'];
  return Object.defineProperties({}, Object.fromEntries(keys.map(key => [key, { enumerable: true, get: () => args()[0][key] }])));
}

/** The Svelte component rendering a React component in its own root. */
export async function reactInSvelte(component) {
  const { React, createRoot } = await react();
  const extra = { component, React, createRoot };
  return (anchor, props) => ReactHost(anchor, new Proxy(props, {
    get: (target, key) => key in extra ? extra[key] : target[key],
    has: (target, key) => key in extra || key in target,
    ownKeys: target => [...new Set([...Reflect.ownKeys(target), ...Object.keys(extra)])],
    getOwnPropertyDescriptor: (target, key) => key in extra ? { enumerable: true, configurable: true, value: extra[key] }
      : Reflect.getOwnPropertyDescriptor(target, key),
  }));
}

/** @testing-library/react with act and fireEvent flushing Svelte inside the act (after React with `reactFlush`). */
export function testingLibrary(rtl, { reactFlush } = {}) {
  const thenable = value => value !== null && typeof value === 'object' && typeof value.then === 'function';
  // With `reactFlush` (react-dom's flushSync), React first renders what the callback changed (a bridge flushes Svelte in
  // its commit), so a port that reads a spec's React store hooks sees a store change and its own state change in one
  // flush, as React's one batched render does; Svelte then flushes what remains, still inside the act.
  const settle = () => {
    reactFlush?.(() => {});
    flushSync();
  };
  const act = (callback) => rtl.act(() => {
    const result = callback();
    if (thenable(result)) return result.then((value) => { settle(); return value; });
    settle();
    return result;
  });
  const wrap = fire => (...args) => {
    let result;
    act(() => { result = fire(...args); });
    return result;
  };
  const fireEvent = Object.assign(wrap(rtl.fireEvent), Object.fromEntries(Object.entries(rtl.fireEvent)
    .filter(([, value]) => typeof value === 'function').map(([key, value]) => [key, wrap(value)])));
  return { ...rtl, act, fireEvent };
}
