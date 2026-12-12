<!-- Port of client-ui-office-frame-forwarding/src/client/View.tsx: native preview, zoom, scroll, playback, and document
     lifetime of one Office tab. Props as the original's (useTabInfo returns the current tab info); refs are {current}
     objects. The original's layout effects come first, in its order, then its passive effects, in its order, so the
     effects of one update run in the order React commits them. The editor is portaled into `viewTarget`, which the
     slideshow shows fullscreen in place. -->
<script>
  import { untrack } from 'svelte';
  import { remoteErrorOf } from '../../gateway/protocol/index.js';
  import { assertNever } from '../../client-modules/packages/util/values/src/index.js';
  import StateDot from '../../primitives/StateDot.svelte';
  import ZoomControls from '../../primitives/ZoomControls.svelte';
  import { useModalLayer } from '../../primitives/hooks.svelte.js';
  import { parseFileAddress } from '../../ported/packages/util/workspace-path/src/index.ts';
  import { OfficeChannelError } from './connection.js';
  import { exitElementFullscreen, isOccludedByFullscreen, requestElementFullscreen } from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/fullscreen.ts';
  import { bindPinchZoom, fitZoom, restoreZoomAnchor } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/zoom.js';
  import { bindTouchSelection } from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/touch-selection.ts';
  import { OfficeInput } from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/input.ts';
  import { previewPages } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/progressive.js';
  import { parseCallbackRectangle } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/selection.js';
  import css from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css';
  import DocumentSurface from './DocumentSurface.svelte';
  import ToolbarButton from './ToolbarButton.svelte';
  import SheetTabs from './SheetTabs.svelte';
  import PreviewOverlay from './PreviewOverlay.svelte';
  import { createFloatingToolbar } from './floating-toolbar.svelte.js';
  import { createPreviewInteraction } from './preview-interaction.svelte.js';

  /** useTabInfo, t, revision, connection, registerPresentation, onFailure, onLoaded; read live. */
  const props = $props();
  const t = (key, params) => props.t(key, params);
  const tab = $derived(props.useTabInfo().tab);
  // The tab's values the original's callbacks and effects depend on, each through its own derived.
  const tabId = $derived(tab.id), tabContentId = $derived(tab.contentId), tabSignal = $derived(tab.signal);
  const tabVisible = $derived(tab.visible), tabActions = $derived(tab.actions);
  const connection = $derived(props.connection), revision = $derived(props.revision);
  const registerPresentation = $derived(props.registerPresentation);

  const viewTarget = globalThis.document.createElement('div');
  // Unmounting, the editor leaves the view target before any effect of the view or its descendants is cleaned up, as
  // React removes a portal's children before the passive cleanups. This effect is the view's first, so its cleanup
  // runs first. It also keeps the surface controls live at that moment: the surface's own cleanup, which Svelte runs
  // before the view's ownership cleanup (React runs the parent's first), clears `surface.current` while its stop is
  // still pending, and the ownership cleanup must await that stop before it releases the document.
  let unmountedSurface;
  $effect.pre(() => () => {
    unmountedSurface = surface.current;
    const node = editor.current;
    if (node?.parentNode === viewTarget) viewTarget.removeChild(node);
  });
  /** Whether another element of the document is fullscreen, covering this view. */
  let occluded = $state(isOccludedByFullscreen(viewTarget));
  let holdingFullscreen = false;
  const visibleNow = () => tab.visible && !occluded;
  const partPanelId = $props.id();
  let doc = $state.raw();
  let current;
  let failure = $state();
  /** Why rendering stopped and the recovery offered for it. */
  let renderStop = $state.raw();
  const renderFailure = $derived(renderStop?.message);
  let fallbackReported = false;
  /** Whether a lost frame-forwarding channel is being replaced. */
  let leaseOffline = $state(false);
  let reconnecting = $state(false);
  /** Whether a frame came late, typically because other views hold the window's frame surfaces. */
  let waitingForFrames = $state(false);
  /** Advances when a lost channel is replaced, so the document remounts. */
  let channelEpoch = $state(0);
  // The render's failure, also set at once when rendering fails, as the original's renderFailureRef.
  let renderFailureNow = untrack(() => renderFailure);
  $effect.pre(() => { renderFailureNow = renderFailure; });
  let retryScroll;
  let zoom = $state(1);
  let fit = $state();
  let reloadPosition;
  const previewLayer = { current: null };
  let readyPages = $state.raw(new Set());
  const pagination = $derived(doc === undefined ? [] : previewPages(doc.info));
  let zoomAnchor;
  const contentView = { current: undefined };
  const documentElement = { current: null };
  const surface = { current: undefined };
  let viewportSize = $state.raw({ width: 1, height: 1 });
  let fitSize = $state.raw({ width: 1, height: 1 });
  let viewportMeasurement;
  const floating = createFloatingToolbar();
  const playbackControls = { current: null };
  let playing = $state(false);
  let viewMount;
  const editor = $state({ current: null });
  const presenting = $derived(playing && tabVisible);
  let playingNow = false;
  let transitioningPlayback = $state(false);
  const playbackTransition = { current: undefined };
  let playbackTask;
  let playbackStopRequested = false;
  let stopPresentation;
  let mounted = true;
  let paused = $state(false);
  let operationBusy = $state(false);
  const busy = $derived(operationBusy || transitioningPlayback);
  const viewport = { current: null };
  const canvas = { current: null };
  const rowHeaders = { current: null };
  const columnHeaders = { current: null };
  const inputQueue = { current: new OfficeInput() };
  const settling = { current: false };
  let opening;
  let openingGeneration = 0;
  let loadingStage = $state();
  let initialPaint = $state(true);
  const docId = $derived(doc?.id), documentType = $derived(doc?.info.documentType);
  const docInfo = $derived(doc?.info), docWidth = $derived(doc?.info.width), docHeight = $derived(doc?.info.height);

  const update = (info) => {
    const previous = current;
    if (previous === undefined || previous.info === info) return;
    const next = { ...previous, info };
    current = next;
    doc = next;
  };
  const openDocumentId = () => {
    const opened = current;
    if (opened === undefined) throw new Error('Office is loading.');
    return opened.id;
  };
  const request = $derived(connection.document(openDocumentId, undefined, update));
  const send = $derived(connection.document(openDocumentId, work => inputQueue.current.send(work), update));
  const paint = $derived.by(() => {
    const owner = connection;
    return (value, generation) => inputQueue.current.send(async () => {
      if (renderFailureNow !== undefined || (value.part !== undefined && value.part !== current?.info.part)) return;
      await owner.requestFrame(openDocumentId(), value, generation);
    });
  });
  const pageReady = (index) => {
    readyPages = index === undefined ? new Set() : new Set([...readyPages, index]);
  };
  const measureSize = (value) => {
    const scroll = viewport.current;
    if (scroll === null || scroll === undefined) return;
    const bounds = scroll.getBoundingClientRect(), previous = viewportMeasurement;
    const sameBox = previous?.element === scroll && previous.bounds.width === bounds.width && previous.bounds.height === bounds.height;
    // Within one outer box, keep the space occupied by either scrollbar reserved for fit. client sizes may grow again
    // when fitting removes those scrollbars. A real container resize starts a fresh fit, including when it grows back.
    const fitted = sameBox
      ? { width: Math.min(previous.fit.width, value.width), height: Math.min(previous.fit.height, value.height) } : value;
    if (previous?.size.width !== value.width || previous.size.height !== value.height) viewportSize = value;
    if (previous?.fit.width !== fitted.width || previous.fit.height !== fitted.height) fitSize = fitted;
    viewportMeasurement = { element: scroll, bounds, size: value, fit: fitted };
  };
  /** Leave a slideshow the Host no longer plays, exiting the fullscreen this view holds. */
  const leavePlayback = () => {
    const exitFullscreen = playingNow;
    playingNow = false;
    playing = false;
    paused = false;
    if (exitFullscreen) void exitElementFullscreen(viewTarget).catch((failure) => {
      console.error('Office fullscreen exit failed.', failure);
    });
  };
  const failRendering = (error) => {
    if (remoteErrorOf(error)?.code === 'office/document-expired' && current !== undefined) {
      onExpiry();
      return;
    }
    const kind = connection.renderStop(error);
    // A lost channel is being replaced; the recovery's outcome arrives as a channel event.
    if (kind === 'recovering' || fallbackReported || !mounted) return;
    playbackStopRequested = true;
    const message = error instanceof Error ? error.message : String(error);
    renderFailureNow = message;
    renderStop = { kind, message };
    leavePlayback();
    if (kind === 'fallback') {
      fallbackReported = true;
      props.onFailure?.(error);
    }
  };
  const failAction = (error) => {
    failure = error instanceof Error ? error.message : String(error);
  };
  const action = (operation) => {
    void operation().then(
      () => { failure = undefined; },
      failAction,
    );
  };
  let partTarget;
  const selectPart = (part) => {
    if (settling.current || playbackTransition.current !== undefined || renderFailureNow !== undefined) return;
    partTarget = part;
    const sending = send;
    action(async () => {
      try { await sending.part(part); }
      finally { if (partTarget === part) partTarget = undefined; }
    });
  };
  const stepPart = (direction) => {
    const parts = current.info.parts;
    const position = parts.findIndex(part => part.index === (partTarget ?? current.info.part));
    const next = parts[position + direction];
    if (next !== undefined) selectPart(next.index);
  };
  // The original's open closes over the connection, tab and revision of its render, and changes with them.
  const open = $derived.by(() => {
    const owner = connection, contentId = tabContentId, ownerTab = tabId, signal = tabSignal, shownRevision = revision;
    // The callback of the render that made this open, as the original's closure holds it; a new callback alone does
    // not make a new open (it is no dependency of the original's useCallback).
    const loaded = untrack(() => props.onLoaded);
    return async (retryExpired = true) => {
      const active = () => mounted && !signal.aborted;
      if (!active()) return;
      failure = undefined;
      leaseOffline = false;
      renderStop = undefined;
      loadingStage = undefined;
      initialPaint = true;
      const generation = ++openingGeneration;
      const file = parseFileAddress(contentId);
      if (file?.scope !== 'session') throw new Error('Office requires a session file address.');
      const openRequest = { address: contentId, owner: ownerTab, revision: shownRevision,
        sessionId: file.sessionId, path: file.path };
      const progress = (stage) => {
        if (active() && openingGeneration === generation) loadingStage = stage;
      };
      const attempt = owner.open(openRequest, progress).catch((error) => {
        if (remoteErrorOf(error)?.code !== 'office/document-expired' || !retryExpired || !active()) throw error;
        return owner.open(openRequest, progress);
      });
      // Failed opens have no document to settle or release; the action still presents their error.
      opening = attempt.catch(() => undefined);
      const reply = await attempt;
      if (!active() || openingGeneration !== generation) return;
      const state = { rendering: reply.rendering, id: reply.documentId, info: reply.info };
      const position = reloadPosition;
      if (position?.type === state.info.documentType) {
        if (state.info.documentType === 'presentation') {
          const part = Math.min(position.part, state.info.parts.length - 1);
          state.info = (await owner.document(() => state.id).part(part)).info;
        }
        zoom = position.zoom;
        fit = position.fit;
        retryScroll = { left: position.left * position.zoom / 15, top: position.top * position.zoom / 15 };
      } else fit = state.info.documentType === 'text' ? 'width' : state.info.documentType === 'presentation' ? 'page' : undefined;
      partTarget = undefined;
      current = state;
      doc = state;
      loaded?.(reply.version);
    };
  });
  const interaction = createPreviewInteraction({
    get documentType() { return documentType; }, get t() { return props.t; }, get request() { return request; },
    get send() { return send; }, inputQueue, get busy() { return busy; }, action, failAction,
    get renderFailure() { return renderFailure; }, get playing() { return playing; }, settling, playbackTransition,
    contentView: () => contentView.current,
  });
  // The original's reload closes over the zoom and fit of its render.
  const reload = $derived.by(() => {
    const shownZoom = zoom, shownFit = fit, reopen = open, owner = connection;
    return (expired = false) => {
      if (settling.current) return;
      settling.current = true;
      operationBusy = true;
      action(async () => {
        try {
          if (current === undefined) await opening;
          const scroll = viewport.current, state = current;
          if (scroll !== null && scroll !== undefined && state !== undefined) reloadPosition = {
            type: state.info.documentType, left: scroll.scrollLeft * 15 / shownZoom, top: scroll.scrollTop * 15 / shownZoom,
            part: state.info.part, zoom: shownZoom, fit: shownFit,
          };
          if (state !== undefined) {
            let retired = expired;
            if (!retired) {
              try { await stopPresentation?.(); }
              catch (error) {
                if (remoteErrorOf(error)?.code !== 'office/document-expired') throw error;
                retired = true;
              }
            }
            if (retired) {
              playbackStopRequested = true;
              leavePlayback();
            }
            const stopped = surface.current?.stop();
            current = undefined;
            doc = undefined;
            interaction.current.reset();
            if (retired) {
              // The retired engine may reject its last paint or slideshow command.
              await Promise.allSettled([playbackTask, stopped]);
              await inputQueue.current.send(() => owner.release(state.id, 'expired'))
                .catch((error) => { console.warn('Office expired receiver cleanup failed.', error); });
            } else {
              await stopped;
              await inputQueue.current.send(() => owner.release(state.id));
            }
          }
          await reopen(!expired);
        } catch (error) {
          failRendering(error);
        } finally {
          settling.current = false;
          operationBusy = false;
          surface.current?.refresh();
        }
      });
    };
  });
  function onExpiry() { if (mounted && !tab.signal.aborted) reload(true); }
  const play = () => {
    if (playbackTransition.current !== undefined) return playbackTask;
    if (playingNow || settling.current || viewport.current === null || viewport.current === undefined || current === undefined)
      return Promise.resolve();
    // Chromium grants fullscreen only while the click is handled, so the request precedes the slideshow start.
    const fullscreen = requestElementFullscreen(viewTarget);
    void fullscreen.catch(() => { /* awaited below */ });
    playbackTransition.current = 'starting';
    playbackStopRequested = false;
    transitioningPlayback = true;
    const stopped = surface.current?.stop();
    const signal = tab.signal, requesting = request, sending = send;
    const operation = (async () => {
      let started = false, entered = false, committed = false;
      // Document visibility does not cancel: macOS hides the page while it moves the window into its fullscreen Space.
      const cancelled = () => !mounted || signal.aborted || !visibleNow() || playbackStopRequested;
      try {
        await fullscreen;
        entered = true;
        await stopped;
        if (cancelled()) return;
        started = await inputQueue.current.send(async () => {
          const size = current?.info;
          if (cancelled() || size === undefined) return false;
          const scale = Math.min(
            (screen.width * devicePixelRatio) / size.width,
            (screen.height * devicePixelRatio) / size.height,
            4096 / size.width,
            4096 / size.height,
          );
          await requesting.presentation({
            action: 'start', pixelWidth: Math.min(4096, Math.round(size.width * scale)),
            pixelHeight: Math.min(4096, Math.round(size.height * scale)), part: size.part,
          });
          return true;
        });
        if (!started || cancelled()) return;
        playingNow = true;
        playing = true;
        paused = false;
        committed = true;
      } finally {
        if (!committed) {
          if (started && !signal.aborted) {
            try { await sending.presentation({ action: 'stop' }); } catch (error) { failRendering(error); }
          }
          if (entered) {
            try { await exitElementFullscreen(viewTarget); } catch (error) { failRendering(error); }
          }
        }
        playbackTransition.current = undefined;
        if (mounted) {
          if (!committed) channelEpoch += 1;
          transitioningPlayback = false;
        }
      }
    })();
    playbackTask = operation;
    return operation;
  };
  const presentation = $derived(documentType === 'presentation');
  const playDisabled = $derived(busy || renderFailure !== undefined || transitioningPlayback);
  const stop = () => {
    if (playbackTransition.current !== undefined) {
      playbackStopRequested = true;
      return playbackTask;
    }
    if (!playingNow) return Promise.resolve();
    playbackTransition.current = 'stopping';
    transitioningPlayback = true;
    const stopped = surface.current?.stop();
    const sending = send;
    const operation = (async () => {
      let nativeStopped = false;
      try {
        try { await stopped; } finally {
          try {
            const part = current.info.part;
            await sending.presentation({ action: 'stop' });
            nativeStopped = true;
            playingNow = false;
            // Slideshow navigation does not select the native preview's current slide.
            try { await sending.part(part); }
            catch (error) { failRendering(error); throw error; }
          }
          finally { await exitElementFullscreen(viewTarget); }
        }
      } finally {
        if (nativeStopped) {
          playingNow = false;
          playing = false;
          paused = false;
          interaction.current.focus();
        }
        playbackTransition.current = undefined;
        if (mounted) transitioningPlayback = false;
      }
    })();
    playbackTask = operation;
    return operation;
  };
  stopPresentation = () => stop();
  const reconnect = async () => {
    if (settling.current) return;
    const id = openDocumentId();
    settling.current = true;
    operationBusy = true;
    try {
      // The outcome, including a refusal, reaches this view as a channel event.
      await inputQueue.current.send(() => connection.recover(id, 'user')).catch(() => { /* reported as a channel event */ });
    } finally {
      settling.current = false;
      operationBusy = false;
    }
  };
  const onKey = (event) => {
    const shown = interaction.current;
    if (presenting && (event.key === 'Tab' || event.key === 'Escape')) return;
    event.stopPropagation();
    if (!shown.isInputTarget(event.target) && event.target !== canvas.current && event.target !== viewport.current) return;
    if (playbackTransition.current !== undefined) {
      event.preventDefault();
      if (event.key === 'Escape') action(stop);
      return;
    }
    if (settling.current || renderFailure !== undefined) {
      event.preventDefault();
      return;
    }
    if (playing) {
      event.preventDefault();
      if (['ArrowLeft', 'ArrowUp', 'PageUp'].includes(event.key)) action(() => send.presentation({ action: 'previous' }));
      else if ([' ', 'ArrowRight', 'ArrowDown', 'Enter', 'PageDown'].includes(event.key))
        action(() => send.presentation({ action: 'next' }));
      return;
    }
    if (event.isComposing) return;
    if (documentType === 'presentation' && !event.ctrlKey && !event.metaKey && !event.altKey && !event.shiftKey
      && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) {
      event.preventDefault();
      stepPart(event.key === 'ArrowLeft' ? -1 : 1);
      return;
    }
    shown.key(event);
  };
  const hasPartTabs = $derived(!playing && (documentType === 'spreadsheet' || documentType === 'presentation'));
  const displayedFailure = $derived(renderFailure ?? failure);
  /** Opaque gaps cover whole-window pixels without clipping the video or page selections. */
  function pageGaps(pages) {
    let bottom = 0;
    return pages.toSorted((a, b) => a.y - b.y).flatMap((page, index) => {
      const top = bottom;
      bottom = Math.max(bottom, page.y + page.height);
      if (index === 0 || page.y <= top) return [];
      return [{ key: page.y, top, height: page.y - top }];
    });
  }
  /** A {current} ref set when its element is created, before any effect runs, and cleared when it goes, as React's. */
  const ref = (holder) => (node) => {
    holder.current = node;
    return () => { if (holder.current === node) holder.current = null; };
  };
  /** The preview layer's ref, and those of the document element and viewport containing it: Svelte attaches an element
   * after its descendants, so the containers' refs are set from their first child, ahead of the surface's effects. */
  const ancestors = (node) => {
    const unset = [ref(previewLayer)(node), ref(documentElement)(node.parentElement), ref(viewport)(node.parentElement.parentElement)];
    return () => { for (const cleanup of unset) cleanup(); };
  };
  const px = (value) => typeof value === 'number' ? `${value}px` : value;
  /** Portal the editor into the view target; unmounting, the view's first effect has already removed it. */
  function portal(node) {
    viewTarget.append(node);
    return { destroy() { if (node.parentNode === viewTarget) viewTarget.removeChild(node); } };
  }

  // The effects, created by the editor's attachment: after every element's ref is set and after the effects of the
  // view's descendants, so that, as React runs a component's effects after its refs are attached and after its
  // children's effects, the surface's effects of an update run before the view's.
  function effects() {
    // Layout effects, in the original's order.
    // The slideshow shows `viewTarget` fullscreen in place: moving a fullscreen element out of the document ends its fullscreen.
    $effect(() => {
      viewMount.append(viewTarget);
      return () => { viewTarget.remove(); };
    });
    $effect(() => {
      viewTarget.className = `${presenting ? css.presentationLayer : css.viewMount}`;
    });
    $effect(() => {
      void docId;
      untrack(() => {
        const retained = retryScroll;
        if (retained !== undefined && viewport.current) {
          viewport.current.scrollLeft = retained.left;
          viewport.current.scrollTop = retained.top;
          retryScroll = undefined;
        }
      });
    });
    $effect(() => {
      const mode = fit, shownPlaying = playing, width = fitSize.width, height = fitSize.height;
      void docWidth; void docHeight;
      untrack(() => {
        const scroll = viewport.current;
        if (!scroll || !doc || !mode || shownPlaying || width <= 1 || height <= 1) return;
        const style = getComputedStyle(scroll);
        zoom = fitZoom(doc.info, {
          width: width - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight),
          height: height - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom),
        }, mode);
      });
    });
    $effect(() => {
      const shownZoom = zoom;
      untrack(() => {
        const scroll = viewport.current, anchor = zoomAnchor;
        if (scroll && anchor) {
          restoreZoomAnchor(scroll, shownZoom, anchor);
          zoomAnchor = undefined;
        }
        surface.current?.refresh();
      });
    });
    useModalLayer(editor, () => presenting, () => { action(stop); });

    // Passive effects, in the original's order.
    $effect(() => {
      mounted = true;
      return () => { mounted = false; playbackStopRequested = true; };
    });
    $effect(() => {
      const owner = connection, signal = tabSignal, opener = open;
      return untrack(() => {
        const close = owner.ownView(async () => {
          mounted = false;
          const opened = opening;
          ++openingGeneration;
          playbackStopRequested = true;
          try { await (surface.current ?? unmountedSurface)?.stop(); }
          catch (error) { console.warn('Office display cleanup failed.', error); }
          try { await playbackTask; }
          catch { /* The playback action already reports its failure. */ }
          try { await exitElementFullscreen(viewTarget); }
          catch (error) { console.error('Office fullscreen exit failed.', error); }
          await inputQueue.current.send(async () => {
            const reply = await opened;
            if (typeof reply?.documentId === 'string') await owner.release(reply.documentId);
          }).catch((error) => { console.error('Office checkpoint release failed', error); });
        });
        if (close === undefined) return undefined;
        mounted = true;
        action(() => opener().catch(failRendering));
        const release = () => { void close(); };
        signal.addEventListener('abort', release, { once: true });
        return () => {
          signal.removeEventListener('abort', release);
          release();
        };
      });
    });
    $effect(() => {
      const owner = connection;
      return untrack(() => {
        const listener = (reply) => {
          if (reply.documentId !== current?.id) return;
          const event = reply.event;
          if (event.kind === 'lease') {
            leaseOffline = !event.connected;
            return;
          }
          if (event.kind === 'expired') {
            onExpiry();
            return;
          }
          if (event.kind === 'channel') {
            switch (event.state) {
              case 'recovering':
                reconnecting = true;
                return;
              case 'reconnected':
                reconnecting = false;
                // The Host stopped the slideshow when it replaced the channel.
                leavePlayback();
                renderStop = undefined;
                channelEpoch += 1;
                return;
              case 'paused':
              case 'unavailable':
                reconnecting = false;
                failRendering(new OfficeChannelError(event.state, event.message ?? ''));
                return;
              default:
                assertNever(event.state);
            }
          }
          if (event.kind === 'failure') {
            failRendering(event.error);
            return;
          }
          if (event.kind === 'presentation') {
            const active = current;
            if (event.part !== active.info.part)
              update({ ...active.info, part: event.part });
            if (event.ended) action(async () => { await stopPresentation?.(); });
            return;
          }
          const payload = event.payload;
          if (event.type === 0) surface.current?.invalidate(parseCallbackRectangle(payload));
          if (event.type === 33 || event.type === 50) surface.current?.headers();
          if (event.type === 13 || event.type === 14) {
            surface.current?.invalidate();
            action(() => send.info());
          }
          interaction.current.callback(event);
        };
        owner.listeners.add(listener);
        return () => {
          owner.listeners.delete(listener);
        };
      });
    });
    $effect(() => {
      const target = viewTarget.ownerDocument;
      const onFullscreenChange = () => {
        const isHolder = target.fullscreenElement === viewTarget;
        occluded = isOccludedByFullscreen(viewTarget);
        if (holdingFullscreen && !isHolder) {
          action(async () => { await stopPresentation?.(); });
        }
        holdingFullscreen = isHolder;
      };
      untrack(onFullscreenChange);
      target.addEventListener('fullscreenchange', onFullscreenChange);
      return () => { target.removeEventListener('fullscreenchange', onFullscreenChange); };
    });
    $effect(() => {
      const shown = docId, visible = tabVisible;
      untrack(() => {
        // A hidden tab cannot show its fullscreen element; the slideshow shows in the window when the tab returns.
        if (shown === undefined || visible || !playingNow) return;
        void exitElementFullscreen(viewTarget).catch((failure) => { console.error('Office fullscreen exit failed.', failure); });
      });
    });
    $effect(() => {
      void docId;
      const shownPlaying = playing;
      untrack(() => {
        if (canvas.current && shownPlaying) canvas.current.focus({ preventScroll: true });
      });
    });
    $effect(() => {
      const shown = docId, shownPlaying = playing, visible = tabVisible;
      return untrack(() => {
        const scroll = viewport.current;
        if (!scroll || shown === undefined || shownPlaying || !visible) return undefined;
        return bindPinchZoom(
          scroll,
          () => ({ zoom, enabled: !settling.current && playbackTransition.current === undefined }),
          (next, anchor) => {
            floating.current.show();
            floating.current.scheduleHide();
            zoomAnchor = anchor;
            fit = undefined;
            zoom = next;
          },
        );
      });
    });
    $effect(() => {
      const shown = docId, shownPlaying = playing, visible = tabVisible, signal = tabSignal, failed = renderFailure;
      return untrack(() => {
        const scroll = viewport.current, target = canvas.current;
        if (!scroll || !target || shown === undefined || shownPlaying || !visible || failed !== undefined) return undefined;
        return bindTouchSelection(scroll, {
          target,
          enabled: () => !signal.aborted && !settling.current && playbackTransition.current === undefined,
          pointer: (touch, type) => {
            interaction.current.pointer({ currentTarget: target, clientX: touch.clientX, clientY: touch.clientY,
              detail: 1, buttons: 1, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false, preventDefault: () => {} }, type);
          },
          release: () => {
            // Document release owns held input after unmount or tab abort.
            if (mounted && !signal.aborted) interaction.current.cancelPointer();
          },
        }, { holdMs: 450, movementTolerance: 8 });
      });
    });
    $effect(() => {
      const shown = docId, type = documentType, shownPlaying = playing, visible = tabVisible;
      void send;
      return untrack(() => {
        const scroll = viewport.current;
        if (!scroll || type !== 'presentation' || shownPlaying || !visible) return undefined;
        void shown;
        let lastWheel = -Infinity;
        const navigate = (event) => {
          if (event.ctrlKey || event.metaKey || event.deltaY === 0 || Math.abs(event.deltaY) <= Math.abs(event.deltaX)) return;
          event.preventDefault();
          if (settling.current) return;
          const now = performance.now();
          if (now - lastWheel > 300) stepPart(event.deltaY > 0 ? 1 : -1);
          lastWheel = now;
        };
        scroll.addEventListener('wheel', navigate, { passive: false });
        return () => { scroll.removeEventListener('wheel', navigate); };
      });
    });
    $effect(() => {
      void docWidth; void docHeight;
      untrack(() => { surface.current?.refresh(); });
    });
    $effect(() => {
      const actions = tabActions, refresh = reload;
      return untrack(() => actions.bindCommands({ refresh }));
    });
    $effect(() => {
      const register = registerPresentation, id = tabId, shownPresentation = presentation, shownPlaying = playing;
      const disabled = playDisabled;
      return untrack(() => {
        if (!shownPresentation || shownPlaying) return undefined;
        return register?.(id, { disabled, play: () => { action(play); } });
      });
    });
  }
</script>

{#snippet button(key, onClick, disabled, active)}
  <ToolbarButton action={key} label={t(key)} disabled={disabled || busy} {active} onClick={() => { action(onClick); }} />
{/snippet}

<div {@attach (node) => { viewMount = node; }} class={css.viewMount}></div>{#if true}<div use:portal {@attach ref(editor)} {@attach effects} class="{css.editor} {playing ? css.playing : ''}"
  onkeydown={onKey} role={presenting ? 'dialog' : undefined} aria-modal={presenting ? true : undefined}
  aria-label={presenting ? t('playbackControls') : undefined}>
  {#if displayedFailure !== undefined}
    <div class={css.error} role="alert">
      {t(renderStop?.kind === 'paused' ? 'channelPaused' : 'failure', { message: displayedFailure })}
      {#if doc === undefined}{@render button('retry', () => open())}{/if}
      {#if doc !== undefined && renderStop?.kind === 'paused'}{@render button('reconnect', reconnect)}{/if}
      {#if renderFailure !== undefined && failure !== undefined}<span>{t('failure', { message: failure })}</span>{/if}
    </div>
  {/if}
  {#if (reconnecting || leaseOffline) && displayedFailure === undefined}<div class={css.notice} role="status">{t('reconnecting')}</div>{/if}
  {#if waitingForFrames && displayedFailure === undefined}<div class={css.notice} role="status">{t('waitingForFrames')}</div>{/if}
  {#if doc === undefined}
    {#if displayedFailure === undefined}<div class={css.opening} role="status" data-document-loading="true">
      <StateDot state="ongoing" size={28} />
      <span>{t(loadingStage === undefined ? 'loading' : loadingStage === 'fonts' ? 'loadingFonts' : loadingStage === 'engine' ? 'loadingEngine' : 'loadingDocument')}</span>
    </div>{/if}
  {:else}
    <div class="{css.documentArea} {doc.info.documentType === 'spreadsheet' && !playing ? css.sheet : ''}"
      id={hasPartTabs ? partPanelId : undefined}
      role={hasPartTabs ? 'tabpanel' : undefined}
      aria-labelledby={hasPartTabs ? `${partPanelId}-sheet-${doc.info.part}` : undefined}
      data-office-document-area="true" onpointermove={(event) => {
        const controls = playbackControls.current;
        // Replaced playback icons can detach before their pointer-leave event reaches the handler.
        if (controls !== null && controls !== undefined) floating.current.onActiveChange(
          (event.target instanceof Node && controls.contains(event.target)) || controls.contains(globalThis.document.activeElement),
        );
        floating.current.onPointerMove(event);
      }} onpointerleave={() => { floating.current.onPointerLeave(); }}>
      {#if pagination.length === 0 && initialPaint && displayedFailure === undefined && !waitingForFrames}<div class={css.painting} role="status">
        <StateDot state="ongoing" size={28} />
        <span>{t('loadingPaint')}</span>
      </div>{/if}
      {#if doc.info.documentType === 'spreadsheet' && !playing}
        <button type="button" class={css.headerCorner} aria-label={t('selectSheet')} onclick={() => { interaction.current.selectHeader(); }}></button>
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class={css.columnHeaders} onclick={(event) => { interaction.current.headerClick(event); }}>
          <div {@attach ref(columnHeaders)}></div>
        </div>
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class={css.rowHeaders} onclick={(event) => { interaction.current.headerClick(event); }}>
          <div {@attach ref(rowHeaders)}></div>
        </div>
      {/if}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_static_element_interactions -->
      <div
        class="{css.viewport} {doc.info.documentType === 'presentation' && !playing ? css.slideViewport : ''}"
        data-office-viewport="true"
        tabindex={doc.info.documentType === 'presentation' && !playing ? 0 : undefined}
        onpointerdown={(event) => {
          if (doc.info.documentType === 'presentation' && !playing) event.currentTarget.focus({ preventScroll: true });
        }}
      >
        <div
          class={css.document}
          style:width={px(playing ? '100%' : Math.max(1, (doc.info.width * zoom) / 15))}
          style:height={px(playing ? '100%' : Math.max(1, (doc.info.height * zoom) / 15))}
        >
          <div {@attach ancestors} class={css.pagePreviews} hidden={playing}></div>
          {#if !playing && displayedFailure === undefined && !waitingForFrames}
            {#each pagination.filter(page => initialPaint && !readyPages.has(page.index)
              && (page.part === undefined || page.part === doc.info.part)) as page (page.index)}
              <div class={css.pageLoading} role="status"
                data-office-page-loading={page.index} style:left={px(page.x * zoom / 15)} style:top={px(page.y * zoom / 15)}
                style:width={px(page.width * zoom / 15)} style:height={px(page.height * zoom / 15)}>
                <StateDot state="ongoing" size={28} />
                <span>{t('loadingPaint')}</span>
              </div>
            {/each}
          {/if}
          <div
            class={css.surface}
            hidden={!tabVisible || occluded}
            style:width={px(playing ? '100%' : Math.min(viewportSize.width, (doc.info.width * zoom) / 15))}
            style:height={px(playing ? '100%' : Math.min(viewportSize.height, (doc.info.height * zoom) / 15))}
          >
            <DocumentSurface document={doc} {connection} {channelEpoch}
              {playing} suspended={transitioningPlayback || leaseOffline} failed={renderFailure !== undefined}
              visible={tabVisible && !occluded} {zoom} {viewport} {documentElement}
              {previewLayer} rows={rowHeaders} columns={columnHeaders} {contentView}
              controls={surface} {send} {paint} failure={failRendering} waiting={(value) => { waitingForFrames = value; }}
              initial={(value) => { initialPaint = value; }} {pageReady} size={measureSize} t={props.t} />
            {#key playing}
              <canvas
                class={css.canvas}
                data-waiting={(playing && waitingForFrames) || undefined}
                style:cursor={interaction.current.cursor}
                {@attach ref(canvas)}
                tabindex="0"
                aria-label={t('editor')}
                onpointerdown={(event) => {
                  if (event.pointerType !== 'touch') event.currentTarget.setPointerCapture(event.pointerId);
                }}
                onpointercancel={(event) => { if (event.pointerType !== 'touch') interaction.current.cancelPointer(); }}
                onlostpointercapture={(event) => { if (event.pointerType !== 'touch') interaction.current.cancelPointer(); }}
                onmousedown={(event) => {
                  interaction.current.pointer(event, 0);
                }}
                onmouseup={(event) => {
                  if (playing) action(() => send.presentation({ action: 'next' }));
                  else interaction.current.pointer(event, 1);
                }}
                onmousemove={(event) => {
                  interaction.current.pointer(event, 2);
                }}
              ></canvas>
            {/key}
          </div>
          {#if !playing && doc.info.documentType === 'text'}
            <div class={css.pageGaps} data-office-page-gaps="true" aria-hidden="true">
              {#each pageGaps(pagination) as gap (gap.key)}
                <div class={css.pageGap} data-office-page-gap="true"
                  style:top="calc({gap.top}px * var(--office-content-scale))"
                  style:height="calc({gap.height}px * var(--office-content-scale))"></div>
              {/each}
            </div>
          {/if}
          <div data-office-interaction-overlay="true" style:opacity={initialPaint && !playing ? 0 : 1}>
            <PreviewOverlay interaction={interaction.current} t={props.t} />
          </div>
        </div>
      </div>
      {#if !playing}<ZoomControls
        className={css.viewControls} {zoom} visible={floating.current.visible}
        labels={{ controls: t('viewControls'), menu: t('zoom'), out: t('zoomOut'), into: t('zoomIn'),
          value: percent => t('zoomValue', { percent }) }}
        fit={doc.info.documentType === 'spreadsheet' ? undefined : {
          label: t(doc.info.documentType === 'text' ? 'fitWidth' : 'fitPage'), selected: fit !== undefined,
          onSelect: () => {
            if (!settling.current) fit = doc.info.documentType === 'text' ? 'width' : 'page';
          },
        }}
        onZoom={(value) => {
          if (!settling.current) { fit = undefined; zoom = value; }
        }} onActiveChange={floating.current.onActiveChange} />{/if}
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      {#if playing}<div {@attach ref(playbackControls)} class={css.playbackControls} role="toolbar" aria-label={t('playbackControls')}
        data-visible={floating.current.visible}
        onpointerenter={() => { floating.current.onActiveChange(true); }}
        onpointerleave={(event) => {
          if (!event.currentTarget.contains(globalThis.document.activeElement)) floating.current.onActiveChange(false);
        }}
        onfocuscapture={() => { floating.current.onActiveChange(true); }}
        onblurcapture={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget) && !event.currentTarget.matches(':hover')) floating.current.onActiveChange(false);
        }}>
        {@render button('previous', () => send.presentation({ action: 'previous' }))}
        {@render button('next', () => send.presentation({ action: 'next' }))}
        {@render button(paused ? 'resume' : 'pause', async () => {
          // The value requested at the click, as the original's handler holds its render's `paused`: two clicks before
          // the first acknowledgement both commit it rather than toggling twice.
          const requested = !paused;
          await send.presentation({ action: 'pause', paused: requested });
          paused = requested;
        })}
        {@render button('stop', stop)}
      </div>{/if}
    </div>
  {/if}
  {#if hasPartTabs}
    <SheetTabs
      parts={doc.info.parts}
      selected={doc.info.part}
      panelId={partPanelId}
      label={t(doc.info.documentType === 'spreadsheet' ? 'sheet' : 'slide')}
      listLabel={t(doc.info.documentType === 'spreadsheet' ? 'sheetList' : 'slideList')}
      onSelect={selectPart}
    />
  {/if}
</div>{/if}
