<!-- Port of client-ui-office-frame-forwarding/src/client/DocumentSurface.tsx: mount lifecycle and document geometry;
     rendering failure never stops content-view synchronization. Refs are {current} objects; the owner passes the same
     props as the original. -->
<script module>
  /** @typedef {{refresh(): void, invalidate(area?: object): void, headers(): void, stop(): Promise<void>}} DocumentSurfaceControls */
</script>
<script>
  import { untrack } from 'svelte';
  import { assertNever } from '../../client-modules/packages/util/values/src/index.js';
  import { MAX_OFFICE_PIXEL_DIMENSION } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/render-limits.js';
  import { measureContentView } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/content-view.js';
  import { ViewportRenderer, renderWindow } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/viewport-renderer.js';
  import { ProgressivePages, previewPages, visiblePage } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/progressive.js';
  import { documentViewport } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/zoom.js';
  import { pageClipPath } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/pages.js';
  import { SheetHeaders } from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/headers.ts';
  import css from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css';

  /** The original's props; `latest` reads them live, as the original's `latest.current`. */
  const latest = $props();
  // Set when the element is created, before the effects below run.
  let element;
  let sync = () => {};
  // Each start waits for the preceding stop to finish.
  let tail = Promise.resolve();
  // Static pages belong to the document, while each selected part mounts a fresh native frame generation.
  let pageCache;
  // The effects' dependencies on the document, each its own derived: an effect reading `latest.document.id` directly
  // would depend on the document object, and rerun for every new one, where React compares the id.
  const documentId = $derived(latest.document.id), info = $derived(latest.document.info);
  const shownPart = $derived(latest.playing ? undefined : latest.document.info.part);
  // The effects, created by the root element's attachment, so that the element is set when they run.
  function effects(node) {
    element = node;
    // Prop changes update FF and input coordinates; only ResizeObserver reports viewport size, so a fit commit cannot
    // synchronously measure and refit itself. (The original's layout effect, ahead of its passive effects.)
    $effect(() => {
      void latest.zoom; void info; void latest.visible; void latest.failed;
      untrack(() => { sync(); });
    });
    $effect(() => {
      void documentId; void latest.connection;
      return () => {
        void pageCache?.dispose();
        pageCache = undefined;
      };
    });
    $effect(() => {
      // The original effect's dependencies; the rest of its render's props are read once, as its closure holds them.
      void documentId; void latest.channelEpoch; void shownPart; void latest.playing; void latest.suspended; void latest.connection;
      return untrack(() => start({ ...latest, document: latest.document }));
    });
  }

  function start(props) {
    const mount = element, scroll = props.viewport.current, documentElement = props.documentElement.current;
    const session = props.connection.frameForwardingSession(props.document.id);
    if (session === undefined || props.suspended) return undefined;
    const mountLifetime = new AbortController();
    let disposed = false, removeEvents = () => {}, detach = () => {}, renderer;
    let creditWaiting = false;
    let pages, headers;
    let playback;
    let stopping, syncing, key = '', headerVersion = 0, syncedHeaders = -1;
    let view, connection, playbackSize = '';
    let paintRatio;
    let contentScale;
    let previewClip;
    const playbackStyles = {};
    const setPlaybackStyle = (property, value) => {
      if (playbackStyles[property] === value) return;
      mount.style[property] = value;
      playbackStyles[property] = value;
    };
    const report = (error) => { if (!disposed) latest.failure(error); };
    const dimensions = () => {
      const size = latest.document.info;
      const ratio = Math.min(scroll.clientWidth / size.width, scroll.clientHeight / size.height);
      const width = Math.max(1, size.width * ratio), height = Math.max(1, size.height * ratio);
      setPlaybackStyle('width', `${width}px`); setPlaybackStyle('height', `${height}px`);
      setPlaybackStyle('left', `${(scroll.clientWidth - width) / 2}px`); setPlaybackStyle('top', `${(scroll.clientHeight - height) / 2}px`);
      const density = Math.min(devicePixelRatio, MAX_OFFICE_PIXEL_DIMENSION / width, MAX_OFFICE_PIXEL_DIMENSION / height);
      return { pixelWidth: Math.max(1, Math.round(width * density)), pixelHeight: Math.max(1, Math.round(height * density)) };
    };
    const demand = (view) => ({ view, width: mount.clientWidth || mount.getBoundingClientRect().width,
      height: mount.clientHeight || mount.getBoundingClientRect().height, deviceScale: devicePixelRatio,
      document: latest.document.info, part: latest.document.info.part,
      visible: latest.visible && globalThis.document.visibilityState === 'visible' });
    const visible = (view) => ({ x: view.x, y: view.y,
      width: demand(view).width / view.scale, height: demand(view).height / view.scale });
    const syncViewport = () => syncing ??= (async () => {
      while (view !== undefined && !disposed && !latest.failed && demand(view).visible) {
        const current = demand(view), plan = renderWindow(current, latest.document.rendering.overscanViewports);
        const ratio = paintRatio ?? { pixelSize: plan.pixelWidth, twipSize: plan.window.width };
        const viewport = documentViewport({ scrollLeft: Math.max(0, view.x) * view.scale, scrollTop: Math.max(0, view.y) * view.scale,
          clientWidth: current.width, clientHeight: current.height }, view.scale * 15, ratio);
        const nextKey = JSON.stringify(viewport), version = headerVersion, changed = nextKey !== key;
        if (!changed && (headers === undefined || version === syncedHeaders)) return;
        if (changed) { await latest.send.viewport(viewport); key = nextKey; }
        // stop() can run while the viewport acknowledgement is pending.
        if (disposed) return;
        if (headers !== undefined) {
          const reply = await latest.send.values({ command: 'ViewRowColumnHeaders', area: viewport });
          // stop() can run while header values are pending.
          if (!disposed && version === headerVersion) {
            headers.update(JSON.parse(reply.value), ratio.pixelSize / (ratio.twipSize * view.scale));
            syncedHeaders = version;
          }
        }
      }
    })().finally(() => { syncing = undefined; });
    const updatePages = () => {
      if (view === undefined || pages === undefined) return;
      const current = latest, part = current.document.info.part, window = session.rx.submittedWindow;
      pages.content(window, visible(view));
      if (demand(view).visible && !current.failed) {
        const info = current.document.info;
        const partial = window !== undefined && (window.width < info.width || window.height < info.height);
        pages.viewport(visiblePage(pages.pages, view.y, part), current.zoom, part, creditWaiting || partial);
      } else void pages.pause();
    };
    const refresh = () => {
      if (disposed) return;
      const current = latest;
      if (!current.playing && current.document.info.part !== props.document.info.part) return;
      session.setVisible(current.visible);
      if (current.playing) {
        const size = dimensions(), key = JSON.stringify(size);
        if (playback !== undefined && key !== playbackSize) {
          playbackSize = key;
          void playback.resize(size.pixelWidth, size.pixelHeight).catch(report);
        }
        return;
      }
      view = measureContentView(mount, documentElement, current.zoom);
      current.contentView.current = view;
      const scale = String(view.scale);
      if (contentScale !== scale) {
        documentElement.style.setProperty('--office-content-scale', scale);
        contentScale = scale;
      }
      renderer?.enable(!current.failed && !current.suspended);
      renderer?.update(demand(view));
      headers?.scroll(view.x * view.scale, view.y * view.scale);
      if (pages !== undefined) {
        if (current.document.info.documentType === 'text') {
          const layer = props.previewLayer.current;
          if (layer === null || layer === undefined) return;
          const rectangles = current.document.info.rectangles, zoom = current.zoom;
          if (previewClip?.layer !== layer || previewClip.rectangles !== rectangles || previewClip.zoom !== zoom) {
            const value = pageClipPath(rectangles, zoom);
            if (previewClip?.layer !== layer || previewClip.value !== value) layer.style.clipPath = value;
            previewClip = { layer, rectangles, zoom, value };
          }
        }
        updatePages();
      }
      void syncViewport().catch(report);
    };
    const resize = () => {
      if (disposed) return;
      latest.size({ width: scroll.clientWidth, height: scroll.clientHeight });
      refresh();
    };
    const starting = tail.then(() => {
      if (disposed) return;
      latest.initial(true);
      if (props.playing) {
        dimensions();
        removeEvents = session.rx.onEvent((event) => {
          if (event.kind === 'failure' || (event.kind === 'error' && event.connectionId === session.rx.connectionId))
            report(new Error(event.error));
        });
        playback = session.startPlayback(mount, (control, signal) => props.send.playback(session, control, signal), report,
          (value) => { latest.waiting(value); }, latest.visible);
        void playback.ready.catch(report);
      } else {
        for (const property of ['left', 'top', 'width', 'height']) mount.style.removeProperty(property);
        detach = session.mount(mount, report, latest.visible);
        const rows = props.rows.current ?? null, columns = props.columns.current ?? null;
        if (rows !== null && columns !== null)
          headers = new SheetHeaders(rows, columns,
            (row, label) => latest.t(row ? 'selectRow' : 'selectColumn', { label }));
        renderer = new ViewportRenderer(props.document.rendering, session.frameTimeoutMs, {
          setView: (value) => { session.setContentView(value); }, setWindow: value => session.rx.setContentWindow(value),
          viewport: () => session.rx.viewport, ready: () => session.ready(mountLifetime.signal),
          paint: async (value, generation) => {
            paintRatio = { pixelSize: value.pixelWidth, twipSize: value.width };
            await syncViewport();
            // Kit's paint part targets a background slide. Writer/Calc paint the active view; setPart selects Calc sheets.
            const { part, ...area } = value;
            if (!disposed) await latest.paint(props.document.info.documentType === 'presentation' && part !== undefined ? { ...area, part } : area, generation);
          },
          retry: error => props.connection.engineViewportStale(error) ? 'stale' : props.connection.frameWaitExpired(error) ? 'credit' : undefined,
          rebuild: () => session.trim(mountLifetime.signal), waiting: (value) => {
            if (disposed) return;
            latest.waiting(value);
            if (creditWaiting !== value) {
              creditWaiting = value;
              updatePages();
            }
          }, failure: report,
        });
        const layer = props.previewLayer.current ?? null;
        if (pageCache === undefined && layer !== null) {
          latest.pageReady(undefined);
          const pagination = previewPages(props.document.info);
          if (pagination.length !== 0) pageCache = new ProgressivePages(
            layer, pagination, props.document.rendering.maxPagePreviewBytes,
            async (page, pixelWidth, pixelHeight) => {
              const reply = await props.send.pagePreview({ ...page, pixelWidth, pixelHeight });
              if (typeof reply.width !== 'number' || typeof reply.height !== 'number' || !(reply.rgba instanceof Uint8Array))
                throw new Error('Invalid Office page response.');
              return { width: reply.width, height: reply.height, rgba: reply.rgba };
            }, (index) => { latest.pageReady(index); }, (error) => { latest.failure(error); });
        }
        pages = pageCache;
        removeEvents = session.rx.onEvent((event) => {
          switch (event.kind) {
            case 'viewport': renderer?.viewportChanged(); break;
            case 'state':
              if (event.channel.state === 'connected' && connection !== event.channel.connectionId) {
                connection = event.channel.connectionId; renderer?.invalidate();
              }
              break;
            case 'content':
              renderer?.content(session.rx.submittedWindow);
              latest.initial(event.submittedGeneration === undefined);
              if (event.submittedGeneration !== undefined) {
                renderer?.presented();
                latest.waiting(false);
              }
              if (props.document.info.documentType === 'presentation') updatePages();
              else if (view !== undefined) pages?.content(session.rx.submittedWindow, visible(view));
              break;
            case 'error':
              if (event.source !== 'presentation') report(new Error(event.error));
              else if (event.connectionId === session.rx.connectionId) renderer?.presentationFailed(new Error(event.error));
              break;
            case 'failure': report(new Error(event.error)); break;
            default: assertNever(event, 'Office frame event');
          }
        });
      }
      resize();
    }).catch(report);
    sync = refresh;
    const observer = new ResizeObserver(resize);
    observer.observe(scroll); observer.observe(documentElement); observer.observe(mount);
    scroll.addEventListener('scroll', refresh, { passive: true });
    globalThis.document.addEventListener('visibilitychange', refresh);
    const controls = {
      refresh,
      invalidate: area => renderer?.invalidate(area),
      headers: () => { headerVersion++; void syncViewport().catch(report); },
      stop: () => {
        if (stopping !== undefined) return stopping;
        disposed = true;
        const rendererStopped = renderer?.stop();
        mountLifetime.abort();
        observer.disconnect(); scroll.removeEventListener('scroll', refresh);
        globalThis.document.removeEventListener('visibilitychange', refresh);
        removeEvents();
        detach();
        stopping = Promise.all([starting, rendererStopped, pages?.pause(), syncing, playback?.stop()]).then(() => {});
        tail = stopping.catch(() => { /* The caller reports cleanup failure. */ });
        return stopping;
      },
    };
    props.controls.current = controls;
    return () => {
      sync = () => {};
      props.controls.current = undefined;
      void controls.stop().catch((error) => { console.warn('Office display cleanup failed.', error); });
    };
  }
</script>
<div {@attach effects} class={css.frameMount} data-office-surface="true"></div>
