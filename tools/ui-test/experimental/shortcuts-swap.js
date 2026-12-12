// The swaps of the ui-shortcuts spec runs: each original module a spec reaches is replaced by its port (vi.mock
// factories call these), Svelte components through office-bridge.svelte.js. With SHORTCUTS_ORIGINAL=1 every factory
// returns the original module instead, which runs the same files as the baseline.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import { vi } from 'vitest';
import { svelteInReact, testingLibrary } from './office-bridge.svelte.js';

const REACT_DOM = ORIGINAL_ROOT+'/packages/client/ui-primitives/node_modules/react-dom/index.js';
const PORT = '../../../app/src/experimental/ui-shortcuts/';
const PORTED = '../../../app/src/ported/packages/client/ui-shortcuts/src/client/';
const CLIENT_MODULES = '../../../app/src/client-modules/packages/client/ui-shortcuts/src/client/';
export const baseline = process.env.SHORTCUTS_ORIGINAL === '1';

// One bridge per component, shared by the spec-facing module and register.js's import of it.
const bridges = new Map();
const bridged = (file) => {
  if (!bridges.has(file)) bridges.set(file, vi.importActual(/* @vite-ignore */ PORT + file).then(m => svelteInReact(m.default, file.replace('.svelte', ''))));
  return bridges.get(file);
};

export const ports = {
  'Reference.tsx': async () => ({ ShortcutReference: await bridged('ShortcutReference.svelte'), ShortcutsRow: await bridged('ShortcutsRow.svelte') }),
  'Editor.tsx': async () => ({ ShortcutEditor: await bridged('ShortcutEditor.svelte') }),
  'Icons.tsx': async () => ({ ShortcutIcon: await bridged('ShortcutIcon.svelte') }),
  'index.ts': () => import(/* @vite-ignore */ PORT + 'register.js'),
  'store.ts': () => import(/* @vite-ignore */ PORTED + 'store.ts'),
  'locales.ts': () => import(/* @vite-ignore */ PORTED + 'locales.ts'),
  'feedback.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'feedback.js'),
  'fixed.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'fixed.js'),
};

/**
 * The vi.mock factory of an original module: its port, or itself for the baseline. The plugin entry reads as a module
 * namespace: the client runtime's loader and registry read optional exports the entry leaves out (`default`,
 * `__esModule` in vendor/loader unwrapExports, `name` and `Config` in vendor/cordis Registry.plugin), which a namespace
 * answers with undefined while vitest's mock of a module throws; its `in` check sees every string key.
 */
export const swap = async (path, importOriginal) => {
  const module = await (baseline ? importOriginal() : ports[path](importOriginal));
  return path === 'index.ts' ? new Proxy({ ...module }, { has: (target, key) => typeof key === 'string' || key in target }) : module;
};
/**
 * The vi.mock factory of the product's modal layer (app/src/primitives/modal-layer.ts) in the commands spec: that spec
 * renders the original React Modal, which registers in the original's layer stack (ui-primitives useModalLayer.ts), so
 * the entry's closeTopModal closes from that stack, as the product's closes the Svelte Modal it renders.
 */
export const modalLayer = async (importOriginal) => {
  const actual = await importOriginal();
  if (baseline) return actual;
  const { closeTopModal } = await import('@dsh-original/packages/client/ui-primitives/src/client/useModalLayer.ts');
  return { ...actual, closeTopModal };
};
/** The vi.mock factory of a ported component register.js imports: the bridge the spec-facing module exports. */
export const registered = async (file, importOriginal) => baseline ? importOriginal() : { default: await bridged(file) };

const ORIGINAL_STYLES = import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/*.module.css');
const STYLES_PREFIX = '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/';
/** The ported copy of a CSS module maps to the original's classes, which the specs select by. */
export const originalCss = (file) => ORIGINAL_STYLES[STYLES_PREFIX + file]().then(module => ({ default: module.default }));

/** @testing-library/react with the bridge flushing React; a container's innerHTML leaves out the bridge's own nodes. */
const BRIDGE_NODES = /<!---->|<template data-svelte-port="[^"]*"><\/template>/g;
const innerHTML = Object.getOwnPropertyDescriptor(Element.prototype, 'innerHTML');
export const testing = async (importOriginal) => {
  if (baseline) return importOriginal();
  const library = testingLibrary(await importOriginal(), { reactFlush: (await import(/* @vite-ignore */ REACT_DOM)).default.flushSync });
  const render = (...args) => {
    const view = library.render(...args);
    Object.defineProperty(view.container, 'innerHTML', {
      configurable: true,
      get() { return innerHTML.get.call(this).replace(BRIDGE_NODES, ''); },
      set(value) { innerHTML.set.call(this, value); },
    });
    return view;
  };
  return { ...library, render };
};
