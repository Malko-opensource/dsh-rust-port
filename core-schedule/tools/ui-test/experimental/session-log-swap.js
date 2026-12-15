// The swaps of the ui-settings-session-log spec runs: each original module a spec reaches is replaced by its port (vi.mock
// factories call these), Svelte components through office-bridge.svelte.js. With SESSION_LOG_ORIGINAL=1 every factory
// returns the original module instead, which runs the same files as the baseline.
import { svelteInReact, testingLibrary } from './office-bridge.svelte.js';

const PORT = '../../../app/src/experimental/ui-settings-session-log/';
const PORTED = '../../../app/src/ported/packages/client/ui-settings-session-log/src/client/';
const CLIENT_MODULES = '../../../app/src/client-modules/packages/client/ui-settings-session-log/src/client/';
export const baseline = process.env.SESSION_LOG_ORIGINAL === '1';

const bridged = async (file) => svelteInReact((await import(/* @vite-ignore */ PORT + file)).default, file.replace('.svelte', ''));

export const ports = {
  'UploadRow.tsx': async () => ({ UploadRow: await bridged('UploadRow.svelte'), UploadToast: await bridged('UploadToast.svelte') }),
  'index.ts': () => import(/* @vite-ignore */ PORT + 'register.js'),
  'upload-preference.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'upload-preference.js'),
  'locales.ts': () => import(/* @vite-ignore */ PORTED + 'locales.ts'),
};

/** The vi.mock factory of an original module: its port, or itself for the baseline. */
export const swap = (path, importOriginal) => baseline ? importOriginal() : ports[path](importOriginal);

const ORIGINAL_STYLES = import.meta.glob('@dsh-original/packages/client/ui-settings-session-log/src/client/*.module.css');
/** The ported copy of a CSS module maps to the original's classes. */
export const originalCss = (file) => Object.entries(ORIGINAL_STYLES).find(([path]) => path.endsWith('/' + file))[1]().then(module => ({ default: module.default }));

/** @testing-library/react with the bridge flushing React; a container's text and markup leave out the bridge's nodes. */
const BRIDGE_NODES = /<!---->|<template data-svelte-port="[^"]*"><\/template>/g;
const innerHTML = Object.getOwnPropertyDescriptor(Element.prototype, 'innerHTML');
export const testing = async (importOriginal) => {
  if (baseline) return importOriginal();
  const reactDom = await import('@dsh-original/packages/client/ui-primitives/node_modules/react-dom/index.js');
  const library = testingLibrary(await importOriginal(), { reactFlush: (reactDom.default ?? reactDom).flushSync });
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
