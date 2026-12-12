// The swaps of the ui-action-cards spec runs (action-cards.test.js): each original module a spec reaches is replaced by
// its port in app/src/action-cards (vi.mock factories call these), React components through office-bridge.svelte.js.
// With ACTION_CARDS_ORIGINAL=1 every factory returns the original module instead, which runs the same files as the
// baseline.
//
// Framework seams the wrappers translate, and nothing else:
// - A registered body's render returns `{component, props}` in the port (registry.js), the Svelte form of the React
//   element the original's createElement returns: the registry's source hands the spec that element.
// - The card frame's bodies are the spec's React render functions: each becomes a port body whose result mounts the
//   spec's element in its own React root, and the frame props it reads are React values: the summary and fallback
//   snippets as React elements over SnippetHost.svelte, Folded as the swapped FoldedText export.
// - The keyed hook `useProjection('actionCards')` is read by a React wrapper in its render, as the original reads it;
//   the port's call is checked for the same key. The bodies hook is the specs' plain selector, read when the port reads it.
import { reactInSvelte, svelteInReact, svelteReady, testingLibrary } from './office-bridge.svelte.js';
import { react } from './parity.js';

export const ORIGINAL_PACKAGE = '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/client/ui-action-cards/';
const PORT = '../../../app/src/action-cards/';
export const baseline = process.env.ACTION_CARDS_ORIGINAL === '1';
// The react-dom of the React the bridges render with (parity.js).
const REACT_DOM = '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/node_modules/react-dom/index.js';

const port = file => import(/* @vite-ignore */ PORT + file);
const svelte = async (file, name) => svelteInReact((await port(file)).default, name);

/** The registry's source as the spec reads it: each body's `{component, props}` as the React element it stands for. */
function elementSource(React, source) {
  const adapted = new WeakMap();
  const adapt = (bodies) => {
    if (!adapted.has(bodies)) adapted.set(bodies, new Map([...bodies].map(([action, body]) => [action, {
      locale: body.locale,
      render: (props, t) => {
        const { component, props: bodyProps } = body.render(props, t);
        return React.createElement(component, bodyProps);
      },
    }])));
    return adapted.get(bodies);
  };
  return { getSnapshot: () => adapt(source.getSnapshot()), subscribe: listener => source.subscribe(listener) };
}

/**
 * The vi.mock factory of src/client/index.ts: the port's register.js, with the provided registry's `source` (which
 * the turnTail entry's inject hands out as `hooks.bodies`) read through elementSource.
 */
export async function index() {
  const register = await port('register.js');
  const { React } = await react();
  return {
    inject: register.inject,
    apply(ctx) {
      register.apply(ctx);
      // Non-strict: the provision is not served until the plugin's fiber is active.
      const registry = ctx.get('actionCards', false);
      registry.source = elementSource(React, registry.source);
    },
  };
}

let cardModule;
/** The vi.mock factory of src/client/Card.tsx: the frame's ports, one instance of each for the run. */
export function card() {
  return cardModule ??= (async () => {
    const { React } = await react();
    const cards = await port('cards.js');
    const { HiddenCardBlock } = await port('HiddenCardBlock.js');
    const PortFolded = (await port('FoldedText.svelte')).default;
    const FoldedText = svelteInReact(PortFolded, 'FoldedText');
    const [Folded, CardBridge, TailBridge, Snippet] = await Promise.all([FoldedText,
      svelte('ActionCard.svelte', 'ActionCard'), svelte('ActionCardTail.svelte', 'ActionCardTail'),
      svelteInReact((await import('./SnippetHost.svelte')).default, 'Snippet')]);
    // A spec's React element as a port body's result: mounted in its own React root (reactInSvelte).
    const ElementHost = await reactInSvelte(function Element({ element }) { return element; });
    const reactFrame = frame => ({
      ...frame,
      summary: React.createElement(Snippet, { snippet: frame.summary }),
      fallback: React.createElement(Snippet, { snippet: frame.fallback }),
      Folded: frame.Folded === PortFolded ? Folded : frame.Folded,
    });
    const portBodies = new WeakMap();
    const bodiesOf = (bodies) => {
      if (!portBodies.has(bodies)) portBodies.set(bodies, new Map([...bodies].map(([action, body]) => [action, {
        locale: body.locale,
        render: (frame, t) => ({ component: ElementHost, props: { element: body.render(reactFrame(frame), t) } }),
      }])));
      return portBodies.get(bodies);
    };
    // The spec's bodies hook over port bodies, read when the port's frame reads it (the specs' hook is a plain
    // selector over a fixed map, so it is not a React hook that must run in the wrapper's render).
    const frameProps = props => ({ ...props, useBodies: svelteReady(select => select(bodiesOf(props.useBodies(value => value)))) });
    function ActionCard(props) {
      return React.createElement(CardBridge, frameProps(props));
    }
    function ActionCardTail(props) {
      const view = props.useProjection('actionCards');
      const useProjection = svelteReady((key, select) => {
        if (key !== 'actionCards') throw new Error(`the port asked useProjection(${JSON.stringify(key)}) where the original asks useProjection("actionCards")`);
        return select === undefined ? view : select(view);
      });
      return React.createElement(TailBridge, { ...frameProps(props), useProjection });
    }
    return { ACTION_CARD_FENCE: cards.ACTION_CARD_FENCE, HiddenCardBlock, FoldedText: Folded, ActionCard, ActionCardTail };
  })();
}

/** The vi.mock factory of src/client/SettingsRow.tsx. */
export async function settingsRow() {
  return { SettingsRow: await svelte('SettingsRow.svelte', 'SettingsRow') };
}

/** The vi.mock factory of @testing-library/react. */
export const testing = async importOriginal => baseline ? importOriginal()
  : testingLibrary(await importOriginal(), { reactFlush: (await import(/* @vite-ignore */ REACT_DOM)).default.flushSync });
