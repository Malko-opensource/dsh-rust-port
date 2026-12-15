// The swaps of the ui-session-panel spec runs (session-panel.test.js): each original module a spec reaches is replaced
// by its port in app/src/session-panel (vi.mock factories call these), components through office-bridge.svelte.js.
// With SESSION_PANEL_ORIGINAL=1 every factory returns the original module instead, which runs the same files as the
// baseline.
//
// Framework seams the wrappers translate, and nothing else:
// - The specs' `useMediaQuery` and ProjectRow's `useProjection` are plain functions of a query or key, not observable
//   selector hooks; the wrapper hands them to the port as they are (svelteReady), so the port calls them with its own
//   query or key, as the original calls them in its render.
// - A spec's renderSlot and renderFactorySlot return React elements: the port's ForwardSlot and FactoryOutlet render a
//   React node (an element, null, text) in its own React root (SpecNodeSlot.svelte) and a product request as the
//   product does.
// - The EnvironmentSection spec calls the component as a function and renders what it returns: the swapped export is
//   the Svelte port when Svelte mounts it (an anchor node first) and a React element of its bridge when called with
//   props.
// - The port's isBehindModal also asks the original primitives' layer stack, where a spec's own modal registers.
// - A rendered container's innerHTML and children leave out the bridge's own nodes: the empty <template> marker each
//   bridged port renders in React's place and Svelte's empty anchor comments.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import { svelteInReact, svelteReady, testingLibrary } from './office-bridge.svelte.js';
import { react } from './parity.js';

const PORT = '../../../app/src/session-panel/';
export const baseline = process.env.SESSION_PANEL_ORIGINAL === '1';
const REACT_DOM = ORIGINAL_ROOT+'/packages/client/ui-primitives/node_modules/react-dom/index.js';

const port = file => import(/* @vite-ignore */ PORT + file);

/** A React component over the bridged port that hands the named plain-function props to the port as they are. */
async function component(file, name, plain = [], { settle = false } = {}) {
  const { React } = await react();
  const Bridge = await svelteInReact((await port(file)).default, name);
  if (plain.length === 0 && !settle) return Bridge;
  function Wrapper(props) {
    // With `settle`, one more render once the port has mounted: the bridge reads the selector hooks in React's render,
    // before the port's own setup runs, where the original reads them after the setup earlier in its render (the
    // panel's createProbeRef, which registers the probe the specs' useProbes answers for).
    const [, force] = React.useReducer(count => count + 1, 0);
    React.useLayoutEffect(() => { if (settle) force(); }, []);
    const next = { ...props };
    for (const key of plain) {
      const fn = props[key];
      if (typeof fn === 'function') next[key] = svelteReady((...args) => fn(...args));
    }
    return React.createElement(Bridge, next);
  }
  Object.defineProperty(Wrapper, 'name', { value: name });
  return Wrapper;
}

/** The port of each original module, by its path under the original package's src/client/. */
export const ports = {
  'index.ts': () => port('register.js'),
  'sections.ts': () => port('sections.js'),
  'visibility.ts': () => import('../../../app/src/client-modules/packages/client/ui-session-panel/src/client/visibility.js'),
  'element-ids.ts': () => import('../../../app/src/client-modules/packages/client/ui-session-panel/src/client/element-ids.js'),
  'SessionPanel.tsx': async () => ({ SessionPanel: await component('SessionPanel.svelte', 'SessionPanel', ['useMediaQuery'], { settle: true }) }),
  'SessionPanelToggle.tsx': async () => ({ SessionPanelToggle: await component('SessionPanelToggle.svelte', 'SessionPanelToggle') }),
  'ProjectRow.tsx': async () => ({ ProjectRow: await component('ProjectRow.svelte', 'ProjectRow', ['useProjection']) }),
  'PanelFold.tsx': async () => ({ PanelFold: await component('PanelFold.svelte', 'PanelFold') }),
  'PanelDetails.tsx': async () => ({ PanelDetails: await component('PanelDetails.svelte', 'PanelDetails') }),
  'EnvironmentSection.tsx': async () => {
    const { React } = await react();
    const Real = (await port('EnvironmentSection.svelte')).default;
    const Bridge = await svelteInReact(Real, 'EnvironmentSection');
    return { EnvironmentSection: function EnvironmentSection(first, second) {
      return first instanceof Node ? Real(first, second) : React.createElement(Bridge, first);
    } };
  },
};

/** The vi.mock factory of an original module: its port, or itself for the baseline. */
export const swap = (path, importOriginal) => baseline ? importOriginal() : ports[path](importOriginal);

/**
 * The vi.mock factory of app/src/ForwardSlot.svelte and app/src/FactoryOutlet.svelte: a spec's handler returns a React
 * node where the port's return slot requests, rendered by SpecNodeSlot.svelte in its own React root.
 */
export async function specSlot(importOriginal) {
  const real = (await importOriginal()).default;
  const SpecNodeSlot = (await import('./SpecNodeSlot.svelte')).default;
  const { React, createRoot } = await react();
  const extra = { Real: real, React, createRoot };
  const component = (anchor, props) => SpecNodeSlot(anchor, new Proxy(props, {
    get: (target, key) => key in extra ? extra[key] : target[key],
    has: (target, key) => key in extra || key in target,
    ownKeys: target => [...new Set([...Reflect.ownKeys(target), ...Object.keys(extra)])],
    getOwnPropertyDescriptor: (target, key) => key in extra ? { enumerable: true, configurable: true, value: extra[key] }
      : Reflect.getOwnPropertyDescriptor(target, key),
  }));
  return { default: component };
}

/**
 * The vi.mock factory of the product's primitives/modal-layer.ts: a spec opens its modal with the original primitives'
 * useModalLayer, whose layer stack is the original module's, so the port's isBehindModal also asks that stack.
 */
export const modalLayer = async (importOriginal) => {
  const actual = await importOriginal();
  if (baseline) return actual;
  const primitives = await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/index.ts');
  return { ...actual, isBehindModal: anchor => actual.isBehindModal(anchor) || primitives.isBehindModal(anchor) };
};

const BRIDGE_NODES = /<!---->|<template data-svelte-port="[^"]*"><\/template>/g;
const innerHTML = Object.getOwnPropertyDescriptor(Element.prototype, 'innerHTML');
const children = Object.getOwnPropertyDescriptor(Element.prototype, 'children');
const firstElementChild = Object.getOwnPropertyDescriptor(Element.prototype, 'firstElementChild');
const marker = node => node.tagName === 'TEMPLATE' && node.hasAttribute('data-svelte-port');

/** The vi.mock factory of @testing-library/react: act and fireEvent flush Svelte; a container hides the bridge's nodes. */
export const testing = async (importOriginal) => {
  if (baseline) return importOriginal();
  const library = testingLibrary(await importOriginal(), { reactFlush: (await import(/* @vite-ignore */ REACT_DOM)).default.flushSync });
  const render = (...args) => {
    const view = library.render(...args);
    Object.defineProperties(view.container, {
      innerHTML: {
        configurable: true,
        get() { return innerHTML.get.call(this).replace(BRIDGE_NODES, ''); },
        set(value) { innerHTML.set.call(this, value); },
      },
      children: { configurable: true, get() { return [...children.get.call(this)].filter(node => !marker(node)); } },
      firstElementChild: { configurable: true, get() { return [...children.get.call(this)].find(node => !marker(node)) ?? null; } },
    });
    return view;
  };
  return { ...library, render };
};
