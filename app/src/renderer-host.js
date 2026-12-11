import {flushSync, mount, unmount} from 'svelte';
import {FiberState} from './ported/vendor/cordis/src/index.js';
import RendererRoot from './RendererRoot.svelte';
import DocumentPortal from './primitives/DocumentPortal.svelte';
import {rendererDocument, rootPresentation} from './document-context.js';
import {documentViewport} from './renderer-viewport.js';

export function createDocumentPortal(page) {
  return function BoundDocumentPortal(anchor, props) {
    return DocumentPortal(anchor, {
      page,
      get children() { return props.children; },
      get onKeyDown() { return props.onKeyDown; },
      get onKeyDownCapture() { return props.onKeyDownCapture; },
    });
  };
}

// Cordis announces unload before withdrawing services and disposes sibling effects
// concurrently. Svelte must detach the old view before those siblings remove its slots.
export function bindRendererDisposal(ctx, renderer) {
  const owners = new Set();
  for (let fiber = ctx.fiber; !owners.has(fiber); fiber = fiber.parent.fiber) owners.add(fiber);
  let failure;
  ctx.on('internal/status', fiber => {
    if (fiber.state !== FiberState.UNLOADING || !owners.has(fiber)) return;
    try {
      renderer.dispose();
    } catch (error) {
      // The service's owned disposer reports cleanup errors through Cordis.
      failure = {error};
    }
  });
  return () => {
    renderer.dispose();
    if (failure) throw failure.error;
  };
}

export function mountApp(container, app, errors) {
  const page = container.ownerDocument;
  const original = [...container.childNodes];
  const context = new Map([
    [rendererDocument, page],
    [rootPresentation, {useDocumentPortal: () => DocumentPortal, viewport: documentViewport(page)}],
  ]);
  let instance;
  const root = {
    unmount() {
      if (!instance) return;
      const mounted = instance;
      instance = undefined;
      try {
        // Mark the subtree closed before Svelte flushes pending slot changes.
        // flushSync(callback) drains those changes before calling its callback.
        mounted.release();
        flushSync();
      } finally {
        unmount(mounted, {outro:false}).catch(errors.options.onUncaughtError);
      }
    },
  };
  try {
    errors.run(() => flushSync(() => {
      const tree = app();
      instance = mount(RendererRoot, {target:container, props:{tree, onUncaughtError:errors.options.onUncaughtError}, context});
    }));
    for (const node of original) if (node.parentNode === container) container.removeChild(node);
    return root;
  } catch (error) {
    try { errors.run(() => root.unmount()); }
    catch (cleanup) { throw new AggregateError([error,cleanup], 'renderer: render and root cleanup failed', {cause:error}); }
    throw error;
  }
}
