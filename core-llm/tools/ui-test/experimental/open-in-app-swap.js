// The swaps of the ui-open-in-app spec runs: each original module a spec reaches is replaced by its port (vi.mock
// factories call these), Svelte components through office-bridge.svelte.js. With OPEN_IN_APP_ORIGINAL=1 every factory
// returns the original module instead, which runs the same files as the baseline.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import { vi } from 'vitest';
import { svelteInReact, testingLibrary } from './office-bridge.svelte.js';
import { react } from './parity.js';

const REACT_DOM = ORIGINAL_ROOT+'/packages/client/ui-primitives/node_modules/react-dom/index.js';
const PORT = '../../../app/src/experimental/ui-open-in-app/';
const CLIENT_MODULES = '../../../app/src/client-modules/packages/client/ui-open-in-app/src/client/';
export const baseline = process.env.OPEN_IN_APP_ORIGINAL === '1';

// One bridge per component, shared by the spec-facing module and (in the plugin run) register.js's import of it, so
// the entry registers the very component the spec compares with.
const bridges = new Map();
export const bridged = (file) => {
  if (!bridges.has(file)) bridges.set(file, vi.importActual(/* @vite-ignore */ PORT + file).then(m => svelteInReact(m.default, file.replace('.svelte', ''))));
  return bridges.get(file);
};
const port = file => import(/* @vite-ignore */ PORT + file);

/** useOpenTargetGesture over the port's gesture core (open-target-gesture.js), as OpenTargetButton.svelte uses it. */
async function gestureHook() {
  const { React } = await react();
  const { openTargetGesture } = await port('open-target-gesture.js');
  return function useOpenTargetGesture(execute, report) {
    const [pending, setPending] = React.useState(false);
    const gesture = React.useRef(undefined);
    gesture.current ??= openTargetGesture(setPending);
    return { pending, act: operation => gesture.current(execute, report, operation) };
  };
}

/** useFileApplications over the port's retained-entry core (file-applications.js), as fileApplications() binds it. */
async function fileApplicationsHook() {
  const { React } = await react();
  const core = await port('file-applications.js');
  return function useFileApplications(target, query, enabled) {
    const retain = React.useCallback(listener => enabled ? core.retainFileApplications(query, target, listener) : () => {}, [enabled, query, target]);
    const snapshot = React.useCallback(() => enabled ? core.fileApplicationsSnapshot(query, target) : core.EMPTY, [enabled, query, target]);
    const state = React.useSyncExternalStore(retain, snapshot, snapshot);
    const refresh = React.useCallback(() => { core.refreshFileApplications(query, target); }, [query, target]);
    return { ...state, refresh };
  };
}

/** The port of each original module, by its path under the original package's src/client/ (index.ts: src/client). */
export const ports = {
  'OpenTargetButton.tsx': async () => ({ OpenTargetButton: await bridged('OpenTargetButton.svelte'), useOpenTargetGesture: await gestureHook() }),
  'OpenInAppAction.tsx': async () => ({ OpenInAppAction: await bridged('OpenInAppAction.svelte') }),
  'OpenPathAction.tsx': async () => ({ OpenPathAction: await bridged('OpenPathAction.svelte'), FileOpenTarget: await bridged('FileOpenTarget.svelte') }),
  'OpenPathEmptyAction.tsx': async () => ({ OpenPathEmptyAction: await bridged('OpenPathEmptyAction.svelte') }),
  'FileRouteAction.tsx': async () => ({ FileRouteAction: await bridged('FileRouteAction.svelte') }),
  'file-applications.ts': async () => ({ useFileApplications: await fileApplicationsHook() }),
  'open-toast.tsx': async () => ({ ...await port('open-toast.js'), OpenInAppToast: await bridged('OpenInAppToast.svelte') }),
  'context-menus.tsx': async () => ({ ...await port('context-menus.js'), ContextMenuApplicationIcon: await bridged('ContextMenuApplicationIcon.svelte') }),
  'index.ts': () => port('register.js'),
  'controller.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'controller.js'),
  'open-path.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'open-path.js'),
  'session-open-with.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'session-open-with.js'),
  'outcome.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'outcome.js'),
  'applications.ts': () => import('../../../app/src/ported/packages/client/ui-open-in-app/src/client/applications.ts'),
  'locales.ts': () => import('../../../app/src/ported/packages/client/ui-open-in-app/src/client/locales.ts'),
};

/** The vi.mock factory of an original module: its port, or itself for the baseline. */
export const swap = (path, importOriginal) => baseline ? importOriginal() : ports[path](importOriginal);
/** The vi.mock factory of a ported component register.js imports: the bridge the spec-facing module exports. */
export const registered = async (file, importOriginal) => baseline ? importOriginal() : { default: await bridged(file) };

const ORIGINAL_STYLES = import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/*.module.css');
const STYLES_PREFIX = '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/';
/** The ported copy of a CSS module maps to the original's classes, which the specs select by. */
export const originalCss = (file) => ORIGINAL_STYLES[STYLES_PREFIX + file]().then(module => ({ default: module.default }));

/** The ported focus.ts: `isMobileDevice` goes through the original primitives namespace, which the plugin spec mocks. */
export const focus = async (importOriginal) => {
  const actual = await importOriginal();
  if (baseline) return actual;
  const primitives = await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/index.ts');
  return { ...actual, isMobileDevice: () => primitives.isMobileDevice() };
};

/**
 * The original focus.ts (ui-primitives) in the open-toast spec. Each device case there stubs a new navigator and calls
 * vi.resetModules() before importing open-toast.tsx, so the original run evaluates a fresh device cache per case. The
 * mock of open-toast.tsx survives vi.resetModules() (vitest keeps mocked modules), and with it the first case's cache;
 * so the cache is kept per navigator object instead, with the original's detection (focus.ts isMobileDevice).
 */
export const deviceFocus = async (importOriginal) => {
  const actual = await importOriginal();
  const devices = new WeakMap();
  const isMobileDevice = () => {
    if (!devices.has(navigator)) {
      const { userAgent, platform, maxTouchPoints } = navigator;
      devices.set(navigator, /Android|iPhone|iPad|iPod/i.test(userAgent) || (platform === 'MacIntel' && maxTouchPoints > 1));
    }
    return devices.get(navigator);
  };
  return { ...actual, isMobileDevice };
};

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
