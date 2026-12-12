// The swaps of the ui-sidebar-terminal spec runs (sidebar-terminal-*.test.js): each original module a spec reaches is
// replaced by its port in app/src/sidebar-terminal (vi.mock factories call these), React components through
// office-bridge.svelte.js. With TERMINAL_ORIGINAL=1 every factory returns the original module instead, which runs the
// same files as the baseline.
//
// Framework seams the wrappers translate, and nothing else:
// - The keyed hook `useTerminal(key, select?)` the specs hand in is a plain closure over the spec's state; the port
//   reads it with the key it computes, so the wrapper hands it on as a ready accessor (svelteReady) made in each React
//   render, as the original reads it in its render.
// - The plugin registers Svelte components; the specs compare them with the components their imports name, which are
//   these React bridges: the swapped index maps each registered port to its bridge, one instance per run.
// - The specs check that a component renders nothing (container.childElementCount, innerHTML): svelteInReact's
//   <template> marker is taken out of the document once the port has mounted (unmarked), and AgentTerminalOpener, which
//   renders no DOM, is mounted into a detached node (headlessBridge).
// - The tab guide icon is a Svelte component; the apply spec renders it with react-dom/server, so its bridge renders the
//   port's markup statically (mounted once into a detached node) inside a `display: contents` span.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import { appendFileSync } from 'node:fs';
import { flushSync, mount, unmount } from 'svelte';
import { svelteInReact, svelteReady, testingLibrary } from './office-bridge.svelte.js';
import { react } from './parity.js';
import { mountComponent } from '../mount.svelte.js';

export const baseline = process.env.TERMINAL_ORIGINAL === '1';
/** TERMINAL_TRACE=<file> appends each swap step, for diagnosing a stalled run. */
export const trace = message => { if (process.env.TERMINAL_TRACE) appendFileSync(process.env.TERMINAL_TRACE, `${new Date().toISOString().slice(11, 19)} ${message}\n`); };
const PORT = '../../../app/src/';
const REACT_DOM = ORIGINAL_ROOT+'/packages/client/ui-primitives/node_modules/react-dom/index.js';
const port = file => import(/* @vite-ignore */ PORT + file);

/** The port's useTerminal read: the spec's closure called with the key and selector the port passes. */
function keyed(React, Bridge, name) {
  function Keyed(props) {
    const useTerminal = props.useTerminal;
    return React.createElement(Bridge, { ...props, useTerminal: svelteReady((key, select) => useTerminal(key, select)) });
  }
  Object.defineProperty(Keyed, 'name', { value: name });
  return Keyed;
}

const files = {
  TerminalBody: ['TerminalBody.svelte', true], LazyTerminalBody: ['LazyTerminalBody.svelte', true],
  TerminalTitle: ['TerminalTitle.svelte', true], TerminalGuide: ['TerminalGuide.svelte', false],
  AgentTerminalOpener: ['AgentTerminalOpener.svelte', false], TerminalRecovery: ['TerminalRecovery.svelte', false],
  TerminalCleanup: ['TerminalCleanup.svelte', false],
};
const bridges = new Map();
/** Ports that render no DOM: bridged without svelteInReact's marker element, which a spec counting nodes would see. */
const headless = new Set(['AgentTerminalOpener']);
/**
 * svelteInReact renders a <template> marker beside the port's nodes. Once the port has mounted (the bridge's layout
 * effect runs before this wrapper's), the marker leaves the document, so the specs' empty-container checks
 * (childElementCount, innerHTML) see only the port's DOM; it is put back before React deletes it. The specs render these
 * components alone or as the only child of a wrapper, so React never places a sibling relative to the marker.
 */
function unmarked(React, Bridge, name) {
  const placed = new WeakSet();
  function Unmarked(props) {
    React.useLayoutEffect(() => {
      const marker = [...document.querySelectorAll(`template[data-svelte-port="${name}"]`)].find(node => !placed.has(node));
      if (marker === undefined) return undefined;
      placed.add(marker);
      const parent = marker.parentNode;
      marker.remove();
      return () => { parent.appendChild(marker); };
    }, []);
    return React.createElement(Bridge, props);
  }
  Object.defineProperty(Unmarked, 'name', { value: name });
  return Unmarked;
}
/** A port with no DOM output, mounted into a detached node for its effects, with its props updated on every commit. */
function headlessBridge(React, Component, name) {
  function Headless(props) {
    const instance = React.useRef(null);
    React.useLayoutEffect(() => {
      const host = document.createElement('div');
      const live = mountComponent(Component, host, props);
      instance.current = live;
      return () => { instance.current = null; void live.destroy(); };
    }, []);
    React.useLayoutEffect(() => { instance.current?.update(props); });
    return null;
  }
  Object.defineProperty(Headless, 'name', { value: name });
  return Headless;
}
/** One React bridge per port component for the whole run, loaded when a spec first reaches it: [port, bridge]. */
function bridged(name) {
  if (!bridges.has(name)) bridges.set(name, (async () => {
    trace('bridge ' + name);
    const { React } = await react();
    const [file, keyedHook] = files[name];
    const component = (await port('sidebar-terminal/' + file)).default;
    if (headless.has(name)) return [component, headlessBridge(React, component, name)];
    const Bridge = await svelteInReact(component, name);
    trace('bridged ' + name);
    const Unmarked = unmarked(React, Bridge, name);
    return [component, keyedHook ? keyed(React, Unmarked, name) : Unmarked];
  })());
  return bridges.get(name);
}
const named = async name => (await bridged(name))[1];

/** vi.mock factories of the original component modules. */
export const terminalBody = async () => ({ TerminalBody: await named('TerminalBody') });
export const lazyTerminalBody = async () => ({ LazyTerminalBody: await named('LazyTerminalBody') });
export const terminalTitle = async () => ({ TerminalTitle: await named('TerminalTitle') });
export const terminalGuide = async () => ({ TerminalGuide: await named('TerminalGuide') });
export const agentTerminalOpener = async () => ({ AgentTerminalOpener: await named('AgentTerminalOpener') });
export const terminalRecovery = async () => ({ TerminalRecovery: await named('TerminalRecovery') });
export const terminalCleanup = async () => ({ TerminalCleanup: await named('TerminalCleanup') });
export const locales = () => port('client-modules/packages/client/ui-sidebar-terminal/src/client/locales.js');
export const terminalTheme = () => port('client-modules/packages/client/ui-sidebar-terminal/src/client/terminal-theme.js');
export const terminalCursor = () => port('client-modules/packages/client/ui-sidebar-terminal/src/client/terminal-cursor.js');
export const hostIndex = () => port('ported/packages/client/ui-sidebar-terminal/src/index.ts');

/** A Svelte icon as a React component react-dom/server can render: the port's markup, mounted once per render. */
function staticIcon(React, Icon) {
  return function StaticIcon(props) {
    const host = document.createElement('div');
    const instance = mount(Icon, { target: host, props });
    flushSync();
    const html = host.innerHTML;
    void unmount(instance);
    return React.createElement('span', { style: { display: 'contents' }, dangerouslySetInnerHTML: { __html: html } });
  };
}

/** The vi.mock factory of src/client/index.ts: the port plugin, its registered Svelte components handed out as bridges. */
export async function index() {
  trace('index');
  const plugin = await port('sidebar-terminal-plugin.js');
  trace('plugin loaded');
  const { React } = await react();
  const map = new Map(await Promise.all(['TerminalGuide', 'LazyTerminalBody', 'TerminalTitle', 'AgentTerminalOpener'].map(bridged)));
  const icons = new Map();
  const reactComponent = component => map.get(component) ?? component;
  const reactIcon = icon => {
    if (!icons.has(icon)) icons.set(icon, staticIcon(React, icon));
    return icons.get(icon);
  };
  const wrap = (service, method, adapt) => new Proxy(service, {
    get: (target, key) => key === method ? (...args) => target[method](...adapt(args)) : Reflect.get(target, key),
  });
  return {
    name: undefined, Config: undefined,
    inject: plugin.inject,
    apply(ctx) {
      const scoped = new Proxy(ctx, {
        get(target, key) {
          if (key === 'slots') return wrap(target.slots, 'register', ([options, component]) => [options, reactComponent(component)]);
          if (key === 'sidebarRightTabs') return wrap(target.sidebarRightTabs, 'register', ([definition]) => [{
            ...definition, guide: definition.guide?.map(entry => ({ ...entry, icon: entry.icon && reactIcon(entry.icon) })),
          }]);
          return Reflect.get(target, key);
        },
      });
      plugin.apply(scoped);
    },
  };
}

/** The vi.mock factory of @testing-library/react. */
export const testing = async importOriginal => baseline ? importOriginal()
  : testingLibrary(await importOriginal(), { reactFlush: (await import(/* @vite-ignore */ REACT_DOM)).default.flushSync });
