// The swaps of the client-ui-forge spec runs: each original module a spec reaches is replaced by its port (vi.mock
// factories call these), React components and hooks through office-bridge.svelte.js. With FORGE_ORIGINAL=1 every factory
// returns the original module instead, which runs the same files as the baseline.
import { hookInReact, svelteInReact, svelteReady, testingLibrary } from './office-bridge.svelte.js';
import { react } from './parity.js';

// The react-dom of the React the bridges render with (parity.js).
const REACT_DOM = '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/node_modules/react-dom/index.js';

export const ORIGINAL_PACKAGE = '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/';
const PORT = '../../../app/src/experimental/client-ui-forge/';
export const baseline = process.env.FORGE_ORIGINAL === '1';

const svelte = async (file, name) => svelteInReact((await import(/* @vite-ignore */ PORT + file)).default, name);

/**
 * A keyed hook (`usePanel(key, select?)`, `useAnnotations(key, select?)`) as the Svelte port calls it, over the values a
 * React wrapper read with the spec's hooks in its render, by key.
 */
const keyed = valueOf => svelteReady((key, select) => select === undefined ? valueOf(key) : select(valueOf(key)));

/**
 * The changes tab: the spec's tab info and keyed hooks are React hooks (its tab info reads two stores through hooks), so a
 * React wrapper reads them in its render, for the keys the port asks.
 */
async function changesTab() {
  const { React } = await react();
  const Bridge = await svelte('ChangesTab.svelte', 'ChangesTab');
  function ChangesTab(props) {
    const info = props.useTabInfo();
    // React hooks run only in this render, before the port reads them, so the wrapper subscribes to the key the original
    // asks for (the spec's hook subscribes to the panel only while visible) and the port must ask for the same key in the
    // same update: a port asking for another key fails the spec at once instead of reading nothing.
    const panelKey = info.tab.visible ? 'visible' : 'inactive';
    const panel = props.usePanel(panelKey);
    const contentId = info.tab.contentId;
    const annotations = props.useAnnotations(contentId);
    const only = (name, subscribed, value) => keyed((key) => {
      if (key !== subscribed) throw new Error(`the port asked ${name}(${JSON.stringify(key)}) where the original asks ${name}(${JSON.stringify(subscribed)})`);
      return value;
    });
    return React.createElement(Bridge, {
      ...props,
      useTabInfo: svelteReady(() => info),
      usePanel: only('usePanel', panelKey, panel),
      useAnnotations: only('useAnnotations', contentId, annotations),
    });
  }
  return { ChangesTab, ChangesView: await svelte('ChangesView.svelte', 'ChangesView') };
}

/** The swapped DiffFile export, whose `type` DiffFileRecorder.svelte calls on each change of a section's props. */
export const diffFileHook = { current: null };

/**
 * The vi.mock factory of the DiffFile port as ChangesView imports it: the port inside DiffFileRecorder.svelte.
 * @param importOriginal - the port itself.
 */
export async function recordedDiffFile(importOriginal) {
  const Real = (await importOriginal()).default;
  const Recorder = (await import('./DiffFileRecorder.svelte')).default;
  return { default: (anchor, props) => Recorder(anchor, new Proxy(props, {
    get: (target, key) => key === 'Real' ? Real : target[key],
    has: (target, key) => key === 'Real' || key in target,
    ownKeys: target => [...new Set([...Reflect.ownKeys(target), 'Real'])],
    getOwnPropertyDescriptor: (target, key) => key === 'Real' ? { enumerable: true, configurable: true, value: Real }
      : Reflect.getOwnPropertyDescriptor(target, key),
  })) };
}

/**
 * The review page and its chat tab: a React wrapper hands the port the spec's SessionProvider as a Svelte component,
 * and the page's media query hook (a hook with an argument) as the value it read in render.
 */
async function reviewPage(importOriginal) {
  const { React } = await react();
  const PageBridge = await svelte('review-page/ReviewPage.svelte', 'ReviewPage');
  const ChatBridge = await svelte('review-page/ReviewChat.svelte', 'ReviewChat');
  const { createReviewConversation } = await import('../../../app/src/experimental/client-ui-forge/review-page/review-conversation.svelte.js');
  // A spec's React SessionProvider as a Svelte component (SessionBridge.svelte), one per provider so its identity holds.
  const SessionBridge = (await import('./SessionBridge.svelte')).default;
  const { createRoot } = await react();
  const sessionProviders = new WeakMap();
  const bridged = (Provider) => {
    if (!sessionProviders.has(Provider)) sessionProviders.set(Provider, (anchor, props) => SessionBridge(anchor, new Proxy(props, {
      get: (target, key) => key === 'Provider' ? Provider : key === 'React' ? React : key === 'createRoot' ? createRoot : target[key],
      has: (target, key) => ['Provider', 'React', 'createRoot'].includes(key) || key in target,
    })));
    return sessionProviders.get(Provider);
  };
  function ReviewPage(props) {
    const coarse = props.useMediaQuery('(pointer: coarse)');
    return React.createElement(PageBridge, {
      ...props,
      useMediaQuery: svelteReady((query) => {
        if (query !== '(pointer: coarse)') throw new Error('the port asked useMediaQuery(' + JSON.stringify(query) + ')');
        return coarse;
      }),
      SessionProvider: bridged(props.SessionProvider),
    });
  }
  function ReviewChat(props) {
    return React.createElement(ChatBridge, { ...props, SessionProvider: bridged(props.SessionProvider) });
  }
  const useReviewConversation = await hookInReact((args) => {
    const conversation = createReviewConversation(() => args()[0], () => args()[1], () => args()[2], () => args()[3]);
    return { get current() {
      const { failed, reference, moveTo, markFilled, start } = conversation;
      return { failed, reference, moveTo, markFilled, start };
    } };
  });
  return {
    ReviewPage, ReviewChat, useReviewConversation, original: await importOriginal(),
    ReviewConversation: await svelte('review-page/ReviewConversation.svelte', 'ReviewConversation'),
    // The port of ReviewChatView as ReviewConversation.svelte imports it (chatView below), so a spec comparing the
    // `views` slot it is handed with the module's export finds the same component.
    ReviewChatView: (await import(/* @vite-ignore */ PORT + 'review-page/ReviewChatView.svelte')).default,
  };
}

/**
 * The vi.mock factory of review-page/ReviewChatView.svelte: one function that is the Svelte port when Svelte mounts it
 * (an anchor node first) and its React bridge when React renders it (props first), so the swapped module can export
 * the very component the ported ReviewConversation hands to the conversation Factory.
 */
export async function chatView(importOriginal) {
  const Real = (await importOriginal()).default;
  const { React } = await react();
  const Bridge = await svelteInReact(Real, 'ReviewChatView');
  return { default: function ReviewChatView(first, second) {
    return first instanceof Node ? Real(first, second) : React.createElement(Bridge, first);
  } };
}
/** The port of each original module, by its path under the original package's src/. */
export const ports = {
  'client/review-page/ReviewPage.tsx': async importOriginal => ({ ReviewPage: (await reviewPage(importOriginal)).ReviewPage }),
  'client/review-page/ReviewChat.tsx': async (importOriginal) => {
    const { ReviewChat, useReviewConversation, ReviewConversation, ReviewChatView, original } = await reviewPage(importOriginal);
    return { ...original, ReviewChat, useReviewConversation, ReviewConversation, ReviewChatView };
  },
  'client/ChangesTab.tsx': changesTab,
  'client/forge-copy.ts': async () => {
    const { createForgeCopy } = await import('../../../app/src/experimental/client-ui-forge/forge-copy.svelte.js');
    const { openOnLabel } = await import('../../../app/src/experimental/client-ui-forge/change-request-card.js');
    return { useForgeCopy: await hookInReact(args => createForgeCopy(args)), openOnLabel };
  },
  'client/lens-filter.ts': async () => {
    const { createLensRun, foldedHunks } = await import('../../../app/src/experimental/client-ui-forge/lens-filter.svelte.js');
    return { useLensRun: await hookInReact(args => createLensRun(() => args()[0])), foldedHunks };
  },
  'client/viewed-files.ts': () => import('../../../app/src/experimental/client-ui-forge/viewed-files.js'),
  'client/lens-version.ts': () => import('../../../app/src/experimental/client-ui-forge/lens-version.js'),
  'client/DiffFile.tsx': async () => {
    const DiffFile = await svelte('DiffFile.svelte', 'DiffFile');
    // The inner component of the original's memoized section, which the specs spy on (DiffFileRecorder.svelte).
    DiffFile.type = function DiffFileSection() { return null; };
    diffFileHook.current = DiffFile;
    return { DiffFile, Counts: await svelte('Counts.svelte', 'Counts') };
  },
  'client/ReviewThread.tsx': async () => {
    const { fileReview } = await import('../../../app/src/experimental/client-ui-forge/file-review.js');
    return {
      ReviewThread: await svelte('ReviewThread.svelte', 'ReviewThread'),
      useFileReview: await hookInReact(args => ({ get current() { return fileReview(args()[0], args()[1]); } })),
    };
  },
  'client/ReviewComposer.tsx': async () => ({ ReviewComposer: await svelte('ReviewComposer.svelte', 'ReviewComposer') }),
  'client/review-queue.ts': () => import('../../../app/src/experimental/client-ui-forge/review-queue.js'),
  'client/section-reach.ts': () => import('../../../app/src/experimental/client-ui-forge/section-reach.js'),
  'client/code-selection.ts': () => import('../../../app/src/experimental/client-ui-forge/code-selection.js'),
};

/** The vi.mock factory of an original module: its port, or itself for the baseline. */
export const swap = (path, importOriginal) => baseline ? importOriginal() : ports[path](importOriginal);
// The ported copy of a CSS module maps to the original's classes, which the specs select by.
// Vite serves a file outside the project only once it is reachable through the module graph (server.fs.allow, or an
// import that import analysis resolved); a computed `import()` of the original stylesheet is neither, and only loaded
// while a cached transform of it remained. The glob makes every original stylesheet a resolved import of this module.
const ORIGINAL_STYLES = import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/**/*.module.css');
const STYLES_PREFIX = '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/';
export const originalCss = (file) => {
  const load = ORIGINAL_STYLES[STYLES_PREFIX + file];
  if (load === undefined) throw new Error('no original stylesheet ' + file);
  return load().then(module => ({ default: module.default }));
};

/**
 * The vi.mock factory of app/src/ForwardSlot.svelte: a spec's handlers return React elements where the port's return
 * slot requests, so a React element renders in its own React root (ReactSlot.svelte) and anything else in the real
 * ForwardSlot.
 */
export async function forwardSlot(importOriginal) {
  const real = (await importOriginal()).default;
  const ReactSlot = (await import('./ReactSlot.svelte')).default;
  const { React, createRoot } = await react();
  const extra = { Real: real, React, createRoot };
  const component = (anchor, props) => ReactSlot(anchor, new Proxy(props, {
    get: (target, key) => key in extra ? extra[key] : target[key],
    has: (target, key) => key in extra || key in target,
    ownKeys: target => [...new Set([...Reflect.ownKeys(target), ...Object.keys(extra)])],
    getOwnPropertyDescriptor: (target, key) => key in extra ? { enumerable: true, configurable: true, value: extra[key] }
      : Reflect.getOwnPropertyDescriptor(target, key),
  }));
  return { default: component };
}
/** The vi.mock factory of @testing-library/react. */
export const testing = async importOriginal => baseline ? importOriginal()
  : testingLibrary(await importOriginal(), { reactFlush: (await import(/* @vite-ignore */ REACT_DOM)).default.flushSync });
