// The swaps of the ui-schedule spec runs: each original module a spec reaches is replaced by its port (vi.mock factories
// call these), React components through office-bridge.svelte.js. With SCHEDULE_ORIGINAL=1 every factory returns the
// original module instead, which runs the same files as the baseline.
import { createRawSnippet } from 'svelte';
import { svelteInReact, svelteReady, testingLibrary } from './office-bridge.svelte.js';
import { react } from './parity.js';

const REACT_DOM = '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/node_modules/react-dom/index.js';
const REACT_DOM_SERVER = '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/node_modules/react-dom/server.browser.js';
const PORT = '../../../app/src/experimental/ui-schedule/';
const CLIENT_MODULES = '../../../app/src/client-modules/packages/client/ui-schedule/src/client/';
export const baseline = process.env.SCHEDULE_ORIGINAL === '1';

const svelte = async (file, name) => svelteInReact((await import(/* @vite-ignore */ PORT + file)).default, name);

let server;
const snippets = new Map();
/**
 * A spec's static React node (an element without handlers, as the TaskMenu spec passes for anchors, headers, labels and
 * icons) as a Svelte snippet rendering the same markup with no wrapper element; text passes as it is. One snippet per
 * markup, so a re-render with equal markup keeps the nodes.
 */
async function staticNode(node) {
  if (node === undefined || node === null || typeof node === 'string' || typeof node === 'number') return node;
  if (server === undefined) { const loaded = await import(/* @vite-ignore */ REACT_DOM_SERVER); server = loaded.renderToStaticMarkup ? loaded : loaded.default; }
  const html = server.renderToStaticMarkup(node);
  if (!snippets.has(html)) snippets.set(html, createRawSnippet(() => ({ render: () => html })));
  return snippets.get(html);
}
/** Synchronous form for render time: the server renderer is loaded before the first bridge renders. */
function staticNodeSync(node) {
  if (node === undefined || node === null || typeof node === 'string' || typeof node === 'number') return node;
  const html = server.renderToStaticMarkup(node);
  if (!snippets.has(html)) snippets.set(html, createRawSnippet(() => ({ render: () => html })));
  return snippets.get(html);
}

/** TaskMenu: its React-node props become snippets of the same static markup. */
async function taskMenu() {
  const { React } = await react();
  await staticNode(React.createElement('span'));
  const Bridge = await svelte('TaskMenu.svelte', 'TaskMenu');
  function TaskMenu(props) {
    return React.createElement(Bridge, {
      ...props,
      anchor: staticNodeSync(props.anchor),
      ...(props.header === undefined ? {} : { header: staticNodeSync(props.header) }),
      ...(props.items === undefined ? {} : {
        items: props.items.map(entry => 'type' in entry ? entry : {
          ...entry,
          label: staticNodeSync(entry.label),
          ...(entry.icon === undefined ? {} : { icon: staticNodeSync(entry.icon) }),
        }),
      }),
    });
  }
  return { TaskMenu };
}

/** ScheduleCatalogAction: its `useAccess(key)` hook takes a key, so the wrapper calls it in React render as the original does. */
async function catalogAction() {
  const { React } = await react();
  const Bridge = await svelte('ScheduleCatalogAction.svelte', 'ScheduleCatalogAction');
  function ScheduleCatalogAction(props) {
    const allowed = props.useAccess('schedule/list');
    return React.createElement(Bridge, {
      ...props,
      useAccess: svelteReady((key) => {
        if (key !== 'schedule/list') throw new Error('the port asked useAccess(' + JSON.stringify(key) + ')');
        return allowed;
      }),
      // The bridge reads a selector hook in React render; the original reads the catalog only once access is granted,
      // so a refused port gets a catalog hook that fails if the port reads it.
      ...(allowed ? {} : { useCatalog: svelteReady(() => { throw new Error('the port read the catalog without access'); }) }),
    });
  }
  return { ScheduleCatalogAction };
}

/** The port of each original module, by its path under the original package's src/client/. */
export const ports = {
  'SessionScheduleMark.tsx': async () => ({ SessionScheduleMark: await svelte('SessionScheduleMark.svelte', 'SessionScheduleMark') }),
  'SessionScheduleHover.tsx': async () => ({
    SessionScheduleHover: await svelte('SessionScheduleHover.svelte', 'SessionScheduleHover'),
    SESSION_HOVER_TASK_LIMIT: (await import(/* @vite-ignore */ PORT + 'SessionScheduleHover.svelte')).SESSION_HOVER_TASK_LIMIT,
  }),
  'DeleteToast.tsx': async () => ({
    ...await import(/* @vite-ignore */ PORT + 'delete-toast.js'),
    ScheduleDeleteToast: await svelte('ScheduleDeleteToast.svelte', 'ScheduleDeleteToast'),
  }),
  'NewSessionLimit.tsx': async () => ({ NewSessionLimit: await svelte('NewSessionLimit.svelte', 'NewSessionLimit') }),
  'ScheduleCreateCard.tsx': async () => ({ ScheduleCreateCard: await svelte('ScheduleCreateCard.svelte', 'ScheduleCreateCard') }),
  'ScheduleTurnCard.tsx': async () => ({ ScheduleTurnCard: await svelte('ScheduleTurnCard.svelte', 'ScheduleTurnCard') }),
  'ScheduleCatalogAction.tsx': catalogAction,
  'TaskMenu.tsx': taskMenu,
  'ClockPicker.tsx': async () => ({ ClockPicker: await svelte('ClockPicker.svelte', 'ClockPicker') }),
  'DatePicker.tsx': async () => ({ DatePicker: await svelte('DatePicker.svelte', 'DatePicker') }),
  'PickerPopover.tsx': async () => ({ PickerPopover: await svelte('PickerPopover.svelte', 'PickerPopover') }),
  'DeliveryHistory.tsx': async () => ({ DeliveryHistory: await svelte('DeliveryHistory.svelte', 'DeliveryHistory') }),
  'TaskEditorFields.tsx': async () => ({
    ...await import(/* @vite-ignore */ PORT + 'task-editor-draft.js'),
    TaskEditorFields: await svelte('TaskEditorFields.svelte', 'TaskEditorFields'),
  }),
  'TaskDetail.tsx': async () => ({ TaskDetail: await svelte('TaskDetail.svelte', 'TaskDetail') }),
  'TaskManagerPage.tsx': async () => ({ TaskManagerPage: await svelte('TaskManagerPage.svelte', 'TaskManagerPage') }),
  'ScheduleTaskTab.tsx': async () => ({ ScheduleTaskTab: await svelte('ScheduleTaskTab.svelte', 'ScheduleTaskTab') }),
  'ScheduleTaskTabTitle.tsx': async () => ({ ScheduleTaskTabTitle: await svelte('ScheduleTaskTabTitle.svelte', 'ScheduleTaskTabTitle') }),
  'ScheduleRecommendations.tsx': async () => ({ ScheduleRecommendations: await svelte('ScheduleRecommendations.svelte', 'ScheduleRecommendations') }),
  'TaskManagerIcon.tsx': async () => ({
    TaskManagerIcon: await svelteInReact((await import('../../../app/src/projected-ui/packages/client/ui-schedule/src/client/TaskManagerIcon/TaskManagerIcon.svelte')).default, 'TaskManagerIcon'),
  }),
  'editor-store.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'editor-store.js'),
  'schedule-format.ts': () => import(/* @vite-ignore */ PORT + 'schedule-format.js'),
  'schedule-create-card.ts': () => import(/* @vite-ignore */ PORT + 'schedule-create-card.js'),
  'schedule-turn.ts': () => import(/* @vite-ignore */ PORT + 'schedule-turn.js'),
  'task-cron.ts': () => import(/* @vite-ignore */ PORT + 'task-cron.js'),
  'editor-timing.ts': () => import(/* @vite-ignore */ PORT + 'editor-timing.js'),
  'catalog-source.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'catalog-source.js'),
  'clear-ended.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'clear-ended.js'),
  'definition.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'definition.js'),
  'session-link.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'session-link.js'),
  'session-schedule-state.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'session-schedule-state.js'),
  'task-record.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'task-record.js'),
  'task-tab-bindings.ts': () => import(/* @vite-ignore */ CLIENT_MODULES + 'task-tab-bindings.js'),
};

/**
 * The plugin entry's swaps (browser-plugin spec): the spec reads which components the entry registers, never renders
 * them, so each component module's port is the Svelte component register.js registers, and the entry is register.js.
 */
const raw = async file => (await import(/* @vite-ignore */ PORT + file)).default;
export const pluginPorts = {
  'index.ts': () => import(/* @vite-ignore */ PORT + 'register.js'),
  'DeleteToast.tsx': async () => ({ ...await import(/* @vite-ignore */ PORT + 'delete-toast.js'), ScheduleDeleteToast: await raw('ScheduleDeleteToast.svelte') }),
  'ScheduleTaskTab.tsx': async () => ({ ScheduleTaskTab: await raw('ScheduleTaskTab.svelte') }),
  'ScheduleTaskTabTitle.tsx': async () => ({ ScheduleTaskTabTitle: await raw('ScheduleTaskTabTitle.svelte') }),
  'ScheduleCatalogAction.tsx': async () => ({ ScheduleCatalogAction: await raw('ScheduleCatalogAction.svelte') }),
  'SessionScheduleHover.tsx': async () => ({
    SessionScheduleHover: await raw('SessionScheduleHover.svelte'),
    SESSION_HOVER_TASK_LIMIT: (await import(/* @vite-ignore */ PORT + 'SessionScheduleHover.svelte')).SESSION_HOVER_TASK_LIMIT,
  }),
  'SessionScheduleMark.tsx': async () => ({ SessionScheduleMark: await raw('SessionScheduleMark.svelte') }),
  'ScheduleTurnCard.tsx': async () => ({ ScheduleTurnCard: await raw('ScheduleTurnCard.svelte') }),
  'locales.ts': () => import('../../../app/src/ported/packages/client/ui-schedule/src/client/locales.ts'),
  'task-manager-locales.ts': () => import('../../../app/src/ported/packages/client/ui-schedule/src/client/task-manager-locales.ts'),
};
export const swapPlugin = (path, importOriginal) => baseline ? importOriginal()
  : (pluginPorts[path] ?? ports[path])(importOriginal);

/** The vi.mock factory of an original module: its port, or itself for the baseline. */
export const swap = (path, importOriginal) => baseline ? importOriginal() : ports[path](importOriginal);

// The ported copy of a CSS module maps to the original's classes, which the specs select by. The glob makes every
// original stylesheet a resolved import of this module (Vite serves a file outside the project only then).
const ORIGINAL_STYLES = import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/*.module.css');
const STYLES_PREFIX = '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-schedule/src/client/';
export const originalCss = (file) => {
  const load = ORIGINAL_STYLES[STYLES_PREFIX + file];
  if (load === undefined) throw new Error('no original stylesheet ' + file);
  return load().then(module => ({ default: module.default }));
};

/**
 * The vi.mock factory of the ported ui-primitives focus.ts: the TaskMenu spec spies on the original primitives'
 * `isMobileDevice` export, so the port's detection goes through that namespace (the spy, or the original detection).
 */
export const focus = async (importOriginal) => {
  const actual = await importOriginal();
  if (baseline) return actual;
  const primitives = await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/index.ts');
  return { ...actual, isMobileDevice: () => primitives.isMobileDevice() };
};

/**
 * The vi.mock factory of @testing-library/react. A rendered container's `innerHTML` leaves out the bridge's own nodes:
 * the empty <template> marker each bridged port renders in React's place and Svelte's empty anchor comments, neither
 * of which the original renders, so a spec's "renders nothing" check reads the port's elements alone.
 */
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
