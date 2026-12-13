// The swaps of the client-ui-office-frame-forwarding test files: each original module a spec reaches is replaced by its
// port (vi.mock factories call these), React components and hooks through office-bridge.svelte.js. With
// OFFICE_ORIGINAL=1 every factory returns the original module instead, which runs the same files as the baseline.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import { hookInReact, liveContext, svelteInReact, testingLibrary } from './office-bridge.svelte.js';

export const ORIGINAL_PACKAGE = ORIGINAL_ROOT+'/packages/experimental/client-ui-office-frame-forwarding/';
const PORT = '../../../app/src/experimental/client-ui-office-frame-forwarding/';
const MODULES = '../../../app/src/client-modules/packages/experimental/client-ui-office-frame-forwarding/src/';
const PORTED = '../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/';
export const baseline = process.env.OFFICE_ORIGINAL === '1';

const svelte = async (file, name) => svelteInReact((await import(/* @vite-ignore */ PORT + file)).default, name);

/** The port of each original module, by its path under the original package's src/. */
export const ports = {
  'client/View.tsx': async () => ({ OfficeView: await svelte('View.svelte', 'OfficeView') }),
  'client/DocumentSurface.tsx': async () => ({ DocumentSurface: await svelte('DocumentSurface.svelte', 'DocumentSurface') }),
  'client/Preview.tsx': async () => ({ Preview: await svelte('Preview.svelte', 'Preview'),
    FrameForwardingAttempt: await svelte('FrameForwardingAttempt.svelte', 'FrameForwardingAttempt') }),
  'client/RetainedViews.tsx': async () => ({ RetainedViews: await svelte('RetainedViews.svelte', 'RetainedViews') }),
  'client/SheetTabs.tsx': async () => ({ SheetTabs: await svelte('SheetTabs.svelte', 'SheetTabs') }),
  'client/PresentationAction.tsx': async () => ({ PresentationAction: await svelte('PresentationAction.svelte', 'PresentationAction') }),
  'client/service.ts': () => import('../../../app/src/experimental/client-ui-office-frame-forwarding/service.js'),
  'client/mount.ts': async () => {
    const { inject, mountOfficePreview } = await import('../../../app/src/experimental/client-ui-office-frame-forwarding/register.js');
    return { inject, mountOfficePreview };
  },
  'client/primitives/use-floating-toolbar.ts': async () => {
    const { createFloatingToolbar } = await import('../../../app/src/experimental/client-ui-office-frame-forwarding/floating-toolbar.svelte.js');
    return { useFloatingToolbar: await hookInReact(() => createFloatingToolbar()) };
  },
  'client/useOfficeSelection.tsx': async () => {
    const module = await import('../../../app/src/experimental/client-ui-office-frame-forwarding/office-selection.svelte.js');
    const Overlay = await svelte('SelectionOverlay.svelte', 'SelectionOverlay');
    return { copyOfficeSelection: module.copyOfficeSelection, selectionNavigationKeys: module.selectionNavigationKeys,
      useOfficeSelection: await hookInReact(args => module.createOfficeSelection(liveContext(args), () => { args()[1](); }),
        (value, _args, React) => ({ ...value, overlay: React.createElement(Overlay, { selection: value }) })) };
  },
  'client/usePreviewInteraction.tsx': async () => {
    const { createPreviewInteraction } = await import('../../../app/src/experimental/client-ui-office-frame-forwarding/preview-interaction.svelte.js');
    const Overlay = await svelte('PreviewOverlay.svelte', 'PreviewOverlay');
    return { usePreviewInteraction: await hookInReact(args => createPreviewInteraction(liveContext(args)),
      (value, args, React) => ({ ...value, overlay: React.createElement(Overlay, { interaction: value, t: args[0].t }) })) };
  },
  'client/connection.ts': () => import('../../../app/src/experimental/client-ui-office-frame-forwarding/connection.js'),
  'client/frame-forwarding.ts': () => import(/* @vite-ignore */ MODULES + 'client/frame-forwarding.js'),
  'client/content-view.ts': () => import(/* @vite-ignore */ MODULES + 'client/content-view.js'),
  'client/pages.ts': () => import(/* @vite-ignore */ MODULES + 'client/pages.js'),
  'client/presentation-store.ts': () => import(/* @vite-ignore */ MODULES + 'client/presentation-store.js'),
  'client/progressive.ts': () => import(/* @vite-ignore */ MODULES + 'client/progressive.js'),
  'client/retained-views.ts': () => import(/* @vite-ignore */ MODULES + 'client/retained-views.js'),
  'client/selection.ts': () => import(/* @vite-ignore */ MODULES + 'client/selection.js'),
  'client/viewport-renderer.ts': () => import(/* @vite-ignore */ MODULES + 'client/viewport-renderer.js'),
  'client/zoom.ts': () => import(/* @vite-ignore */ MODULES + 'client/zoom.js'),
  'render-limits.ts': () => import(/* @vite-ignore */ MODULES + 'render-limits.js'),
  'client/fullscreen.ts': () => import(/* @vite-ignore */ PORTED + 'fullscreen.ts'),
  'client/headers.ts': () => import(/* @vite-ignore */ PORTED + 'headers.ts'),
  'client/input.ts': () => import(/* @vite-ignore */ PORTED + 'input.ts'),
  'client/touch-selection.ts': () => import(/* @vite-ignore */ PORTED + 'touch-selection.ts'),
  'client/locales.ts': () => import(/* @vite-ignore */ PORTED + 'locales.ts'),
};

/** The vi.mock factory of an original module: its port, or itself for the baseline. */
export const swap = (path, importOriginal) => baseline ? importOriginal() : ports[path]();
/** The ported copy of a CSS module maps to the original's classes, which the specs select by. */
// Vite serves a file outside the project only once it is reachable through the module graph (server.fs.allow, or an
// import that import analysis resolved); a computed `import()` of the original stylesheet is neither, and only loaded
// while a cached transform of it remained. The glob makes every original stylesheet a resolved import of this module.
const ORIGINAL_STYLES = import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/**/*.module.css');
const STYLES_PREFIX = '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/';
export const originalCss = (file) => {
  const load = ORIGINAL_STYLES[STYLES_PREFIX + file];
  if (load === undefined) throw new Error('no original stylesheet ' + file);
  return load().then(module => ({ default: module.default }));
};
/** The vi.mock factory of @testing-library/react. */
export const testing = async importOriginal => baseline ? importOriginal() : testingLibrary(await importOriginal());
