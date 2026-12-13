// The swaps of the ui-brand-official spec runs: each original module a spec reaches is replaced by its port (vi.mock
// factories call these), Svelte components through office-bridge.svelte.js. With BRAND_ORIGINAL=1 every factory returns
// the original module instead, which runs the same files as the baseline.
import { createRawSnippet } from 'svelte';
import { svelteInReact } from './office-bridge.svelte.js';
import { react } from './parity.js';

const PORT = '../../../app/src/experimental/ui-brand-official/';
const PORTED = '../../../app/src/ported/packages/client/ui-brand-official/src/client/home-whale/';
const PROJECTED = '../../../app/src/projected-ui/packages/client/ui-brand-official/src/client/Brand/';
export const baseline = process.env.BRAND_ORIGINAL === '1';

/**
 * A React component rendering a Svelte port that wraps React children (PixelWhale's `children`): the port receives a
 * `children` snippet rendering one `display: contents` element, and the React children are portaled into it, so they
 * sit where the port renders its children and their native clicks bubble through the port's elements.
 */
async function svelteWithChildren(Component, name) {
  const { React } = await react();
  const { createPortal } = (await import('@dsh-original/packages/client/ui-primitives/node_modules/react-dom/index.js')).default;
  const Inner = await svelteInReact(Component, name);
  function Bridge({ children, ...props }) {
    const [slot, setSlot] = React.useState(null);
    const snippet = React.useRef(null);
    snippet.current ??= createRawSnippet(() => ({
      render: () => '<div style="display: contents"></div>',
      setup: (node) => { setSlot(node); return () => { setSlot(current => current === node ? null : current); }; },
    }));
    return React.createElement(React.Fragment, null, React.createElement(Inner, { ...props, children: snippet.current }),
      slot === null ? null : createPortal(children, slot));
  }
  Object.defineProperty(Bridge, 'name', { value: name });
  return Bridge;
}

export const ports = {
  'index.ts': () => import(/* @vite-ignore */ PORT + 'register.js'),
  'Brand.tsx': async () => ({
    OfficialBrandMark: await svelteInReact((await import(/* @vite-ignore */ PROJECTED + 'OfficialBrandMark.svelte')).default, 'OfficialBrandMark'),
    OfficialBrandName: await svelteInReact((await import(/* @vite-ignore */ PROJECTED + 'OfficialBrandName.svelte')).default, 'OfficialBrandName'),
  }),
  'PixelWhale.tsx': async () => ({ PixelWhale: await svelteWithChildren((await import(/* @vite-ignore */ PORT + 'PixelWhale.svelte')).default, 'PixelWhale') }),
  'renderer.ts': () => import(/* @vite-ignore */ PORTED + 'renderer.ts'),
  'code-fill.ts': () => import(/* @vite-ignore */ PORTED + 'code-fill.ts'),
  'artwork.ts': () => import(/* @vite-ignore */ PORTED + 'artwork.ts'),
};

/** The vi.mock factory of an original module: its port, or itself for the baseline. */
export const swap = (path, importOriginal) => baseline ? importOriginal() : ports[path](importOriginal);

/**
 * The vi.mock factory of the ported renderer the PixelWhale port imports, in the frame spec: that spec replaces the
 * original renderer with a spy (vi.mock of home-whale/renderer.ts), so the port reaches the same spy.
 */
export const spiedRenderer = () => import('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/renderer.ts');

const ORIGINAL_STYLES = import.meta.glob('@dsh-original/packages/client/ui-brand-official/src/client/home-whale/*.module.css');
/** The ported copy of a CSS module maps to the original's classes. */
export const originalCss = (file) => Object.entries(ORIGINAL_STYLES).find(([path]) => path.endsWith('/' + file))[1]().then(module => ({ default: module.default }));
