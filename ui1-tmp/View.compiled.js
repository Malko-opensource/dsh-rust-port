import 'svelte/internal/init-operations';
import 'svelte/internal/disclose-version';
import * as $ from 'svelte/internal/client';
import { untrack } from 'svelte';
import { remoteErrorOf } from '../../gateway/protocol/index.js';
import { assertNever } from '../../client-modules/packages/util/values/src/index.js';
import StateDot from '../../primitives/StateDot.svelte';
import ZoomControls from '../../primitives/ZoomControls.svelte';
import { useModalLayer } from '../../primitives/hooks.svelte.js';
import { parseFileAddress } from '../../ported/packages/util/workspace-path/src/index.ts';
import { OfficeChannelError } from './connection.js';

import {
	exitElementFullscreen,
	isOccludedByFullscreen,
	requestElementFullscreen
} from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/fullscreen.ts';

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

var rest_excludes = new Set(['$$slots', '$$events', '$$legacy']);
var root = $.from_html(`<span> </span>`);
var root_1 = $.from_html(`<div role="alert"> <!> <!> <!></div>`);
var root_2 = $.from_html(`<div role="status"> </div>`);
var root_3 = $.from_html(`<div role="status" data-document-loading=""><!> <span> </span></div>`);
var root_4 = $.from_html(`<div role="status"><!> <span> </span></div>`);
var root_5 = $.from_html(`<button type="button"></button> <div><div></div></div> <div><div></div></div>`, 1);
var root_6 = $.from_html(`<canvas tabindex="0"></canvas>`);
var root_7 = $.from_html(`<div data-office-page-gap=""></div>`);
var root_8 = $.from_html(`<div data-office-page-gaps="" aria-hidden="true"></div>`);
var root_9 = $.from_html(`<div role="toolbar"><!> <!> <!> <!></div>`);
var root_10 = $.from_html(`<div data-office-document-area=""><!> <!> <div data-office-viewport=""><div><div></div> <!> <div><!> <!></div> <!> <div data-office-interaction-overlay=""><!></div></div></div> <!> <!></div>`);
var root_11 = $.from_html(`<div><!> <!> <!> <!> <!></div>`);
var root_12 = $.from_html(`<div></div><!>`, 1);

export default function View($$anchor, $$props) {
	const /** useTabInfo, t, revision, connection, registerPresentation, onFailure, onLoaded; read live. */
	// The tab's values the original's callbacks and effects depend on, each through its own derived.
	/** Whether another element of the document is fullscreen, covering this view. */
	partPanelId = $.props_id();

	$.push($$props, true);

	const /** Why rendering stopped and the recovery offered for it. */
	/** Whether a lost frame-forwarding channel is being replaced. */
	/** Whether a frame came late, typically because other views hold the window's frame surfaces. */
	/** Advances when a lost channel is replaced, so the document remounts. */
	// The render's failure, also set at once when rendering fails, as the original's renderFailureRef.
	// Within one outer box, keep the space occupied by either scrollbar reserved for fit. client sizes may grow again
	// when fitting removes those scrollbars. A real container resize starts a fresh fit, including when it grows back.
	/** Leave a slideshow the Host no longer plays, exiting the fullscreen this view holds. */
	// A lost channel is being replaced; the recovery's outcome arrives as a channel event.
	// The original's open closes over the connection, tab and revision of its render, and changes with them.
	// Failed opens have no document to settle or release; the action still presents their error.
	// The original's reload closes over the zoom and fit of its render.
	// The retired engine may reject its last paint or slideshow command.
	// Chromium grants fullscreen only while the click is handled, so the request precedes the slideshow start.
	/* awaited below */
	// Document visibility does not cancel: macOS hides the page while it moves the window into its fullscreen Space.
	// Slideshow navigation does not select the native preview's current slide.
	// The outcome, including a refusal, reaches this view as a channel event.
	/* reported as a channel event */
	/** Opaque gaps cover whole-window pixels without clipping the video or page selections. */
	/** A {current} ref set when its element is created, before any effect runs, and cleared when it goes, as React's. */
	/** The preview layer's ref, and those of the document element and viewport containing it: Svelte attaches an element
	 * after its descendants, so the containers' refs are set from their first child, ahead of the surface's effects. */
	/** Portal the editor into the view target; removing only itself when it unmounts. */
	// The effects, created by the editor's attachment: after every element's ref is set and after the effects of the
	// view's descendants, so that, as React runs a component's effects after its refs are attached and after its
	// children's effects, the surface's effects of an update run before the view's.
	// Layout effects, in the original's order.
	// The slideshow shows `viewTarget` fullscreen in place: moving a fullscreen element out of the document ends its fullscreen.
	// Passive effects, in the original's order.
	/* The playback action already reports its failure. */
	// The Host stopped the slideshow when it replaced the channel.
	// A hidden tab cannot show its fullscreen element; the slideshow shows in the window when the tab returns.
	// Document release owns held input after unmount or tab abort.
	button = (
		$$anchor,
		key = $.noop,
		onClick = $.noop,
		disabled = $.noop,
		active = $.noop
	) => {
		{
			let $0 = $.derived(() => t(key()));
			let $1 = $.derived(() => disabled() || $.get(busy));

			ToolbarButton($$anchor, {
				get action() {
					return key();
				},

				get label() {
					return $.get($0);
				},

				get disabled() {
					return $.get($1);
				},

				get active() {
					return active();
				},

				onClick: () => {
					action(onClick());
				}
			});
		}
	};

	const props = $.rest_props($$props, rest_excludes);
	const t = (key, params) => $$props.t(key, params);
	const tab = $.derived(() => $$props.useTabInfo().tab);
	const tabId = $.derived(() => $.get(tab).id);
	const tabContentId = $.derived(() => $.get(tab).contentId);
	const tabSignal = $.derived(() => $.get(tab).signal);
	const tabVisible = $.derived(() => $.get(tab).visible);
	const tabActions = $.derived(() => $.get(tab).actions);
	const connection = $.derived(() => $$props.connection);
	const revision = $.derived(() => $$props.revision);
	const registerPresentation = $.derived(() => $$props.registerPresentation);
	const viewTarget = globalThis.document.createElement('div');
	let occluded = $.state($.proxy(isOccludedByFullscreen(viewTarget)));
	let holdingFullscreen = false;
	const visibleNow = () => $.get(tab).visible && !$.get(occluded);
	let doc = $.state(void 0);
	let current;
	let failure = $.state(void 0);
	let renderStop = $.state(void 0);
	const renderFailure = $.derived(() => $.get(renderStop)?.message);
	let fallbackReported = false;
	let leaseOffline = $.state(false);
	let reconnecting = $.state(false);
	let waitingForFrames = $.state(false);
	let channelEpoch = $.state(0);
	let renderFailureNow = untrack(() => $.get(renderFailure));

	$.user_pre_effect(() => {
		renderFailureNow = $.get(renderFailure);
	});

	let retryScroll;
	let zoom = $.state(1);
	let fit = $.state(void 0);
	let reloadPosition;
	const previewLayer = { current: null };
	let readyPages = $.state(new Set());
	const pagination = $.derived(() => $.get(doc) === undefined ? [] : previewPages($.get(doc).info));
	let zoomAnchor;
	const contentView = { current: undefined };
	const documentElement = { current: null };
	const surface = { current: undefined };
	let viewportSize = $.state({ width: 1, height: 1 });
	let fitSize = $.state({ width: 1, height: 1 });
	let viewportMeasurement;
	const floating = createFloatingToolbar();
	const playbackControls = { current: null };
	let playing = $.state(false);
	let viewMount;
	const editor = $.proxy({ current: null });
	const presenting = $.derived(() => $.get(playing) && $.get(tabVisible));
	let playingNow = false;
	let transitioningPlayback = $.state(false);
	const playbackTransition = { current: undefined };
	let playbackTask;
	let playbackStopRequested = false;
	let stopPresentation;
	let mounted = true;
	let paused = $.state(false);
	let operationBusy = $.state(false);
	const busy = $.derived(() => $.get(operationBusy) || $.get(transitioningPlayback));
	const viewport = { current: null };
	const canvas = { current: null };
	const rowHeaders = { current: null };
	const columnHeaders = { current: null };
	const inputQueue = { current: new OfficeInput() };
	const settling = { current: false };
	let opening;
	let openingGeneration = 0;
	let loadingStage = $.state(void 0);
	let initialPaint = $.state(true);
	const docId = $.derived(() => $.get(doc)?.id);
	const documentType = $.derived(() => $.get(doc)?.info.documentType);
	const docInfo = $.derived(() => $.get(doc)?.info);
	const docWidth = $.derived(() => $.get(doc)?.info.width);
	const docHeight = $.derived(() => $.get(doc)?.info.height);

	const update = (info) => {
		const previous = current;

		if (previous === undefined || previous.info === info) return;

		const next = { ...previous, info };

		current = next;
		$.set(doc, next);
	};

	const openDocumentId = () => {
		const opened = current;

		if (opened === undefined) throw new Error('Office is loading.');

		return opened.id;
	};

	const request = $.derived(() => $.get(connection).document(openDocumentId, undefined, update));
	const send = $.derived(() => $.get(connection).document(openDocumentId, (work) => inputQueue.current.send(work), update));

	const paint = $.derived(() => {
		const owner = $.get(connection);

		return (value, generation) => inputQueue.current.send(async () => {
			if (renderFailureNow !== undefined || value.part !== undefined && value.part !== current?.info.part) return;

			await owner.requestFrame(openDocumentId(), value, generation);
		});
	});

	const pageReady = (index) => {
		$.set(readyPages, index === undefined ? new Set() : new Set([...$.get(readyPages), index]));
	};

	const measureSize = (value) => {
		const scroll = viewport.current;

		if (scroll === null || scroll === undefined) return;

		const bounds = scroll.getBoundingClientRect(),
			previous = viewportMeasurement;

		const sameBox = previous?.element === scroll && previous.bounds.width === bounds.width && previous.bounds.height === bounds.height;

		// Within one outer box, keep the space occupied by either scrollbar reserved for fit. client sizes may grow again
		// when fitting removes those scrollbars. A real container resize starts a fresh fit, including when it grows back.
		const fitted = sameBox
			? {
				width: Math.min(previous.fit.width, value.width),
				height: Math.min(previous.fit.height, value.height)
			}
			: value;

		if (previous?.size.width !== value.width || previous.size.height !== value.height) $.set(viewportSize, value);
		if (previous?.fit.width !== fitted.width || previous.fit.height !== fitted.height) $.set(fitSize, fitted);

		viewportMeasurement = { element: scroll, bounds, size: value, fit: fitted };
	};

	/** Leave a slideshow the Host no longer plays, exiting the fullscreen this view holds. */
	const leavePlayback = () => {
		const exitFullscreen = playingNow;

		playingNow = false;
		$.set(playing, false);
		$.set(paused, false);

		if (exitFullscreen) void exitElementFullscreen(viewTarget).catch((failure) => {
			console.error('Office fullscreen exit failed.', failure);
		});
	};

	const failRendering = (error) => {
		if (remoteErrorOf(error)?.code === 'office/document-expired' && current !== undefined) {
			onExpiry();

			return;
		}

		const kind = $.get(connection).renderStop(error);

		// A lost channel is being replaced; the recovery's outcome arrives as a channel event.
		if (kind === 'recovering' || fallbackReported || !mounted) return;

		playbackStopRequested = true;

		const message = error instanceof Error ? error.message : String(error);

		renderFailureNow = message;
		$.set(renderStop, { kind, message });
		leavePlayback();

		if (kind === 'fallback') {
			fallbackReported = true;
			$$props.onFailure?.(error);
		}
	};

	const failAction = (error) => {
		$.set(failure, error instanceof Error ? error.message : String(error), true);
	};

	const action = (operation) => {
		void operation().then(
			() => {
				$.set(failure, undefined);
			},
			failAction
		);
	};

	let partTarget;

	const selectPart = (part) => {
		if (settling.current || playbackTransition.current !== undefined || renderFailureNow !== undefined) return;

		partTarget = part;

		const sending = $.get(send);

		action(async () => {
			try {
				await sending.part(part);
			} finally {
				if (partTarget === part) partTarget = undefined;
			}
		});
	};

	const stepPart = (direction) => {
		const parts = current.info.parts;
		const position = parts.findIndex((part) => part.index === (partTarget ?? current.info.part));
		const next = parts[position + direction];

		if (next !== undefined) selectPart(next.index);
	};

	// The original's open closes over the connection, tab and revision of its render, and changes with them.
	const open = $.derived(() => {
		const owner = $.get(connection),
			contentId = $.get(tabContentId),
			ownerTab = $.get(tabId),
			signal = $.get(tabSignal),
			shownRevision = $.get(revision);

		return async (retryExpired = true) => {
			const active = () => mounted && !signal.aborted;

			if (!active()) return;

			$.set(failure, undefined);
			$.set(leaseOffline, false);
			$.set(renderStop, undefined);
			$.set(loadingStage, undefined);
			$.set(initialPaint, true);

			const generation = ++openingGeneration;
			const file = parseFileAddress(contentId);

			if (file?.scope !== 'session') throw new Error('Office requires a session file address.');

			const openRequest = {
				address: contentId,
				owner: ownerTab,
				revision: shownRevision,
				sessionId: file.sessionId,
				path: file.path
			};

			const progress = (stage) => {
				if (active() && openingGeneration === generation) $.set(loadingStage, stage, true);
			};

			const attempt = owner.open(openRequest, progress).catch((error) => {
				if (remoteErrorOf(error)?.code !== 'office/document-expired' || !retryExpired || !active()) throw error;

				return owner.open(openRequest, progress);
			});

			// Failed opens have no document to settle or release; the action still presents their error.
			opening = attempt.catch(() => undefined);

			const reply = await attempt;

			if (!active() || openingGeneration !== generation) return;

			const state = {
				rendering: reply.rendering,
				id: reply.documentId,
				info: reply.info
			};

			const position = reloadPosition;

			if (position?.type === state.info.documentType) {
				if (state.info.documentType === 'presentation') {
					const part = Math.min(position.part, state.info.parts.length - 1);

					state.info = (await owner.document(() => state.id).part(part)).info;
				}

				$.set(zoom, position.zoom, true);
				$.set(fit, position.fit, true);

				retryScroll = {
					left: position.left * position.zoom / 15,
					top: position.top * position.zoom / 15
				};
			} else $.set(
				fit,
				state.info.documentType === 'text'
					? 'width'
					: state.info.documentType === 'presentation' ? 'page' : undefined,
				true
			);

			partTarget = undefined;
			current = state;
			$.set(doc, state);
			$$props.onLoaded?.(reply.version);
		};
	});

	const interaction = createPreviewInteraction({
		get documentType() {
			return $.get(documentType);
		},

		get t() {
			return $$props.t;
		},

		get request() {
			return $.get(request);
		},

		get send() {
			return $.get(send);
		},
		inputQueue,
		get busy() {
			return $.get(busy);
		},
		action,
		failAction,
		get renderFailure() {
			return $.get(renderFailure);
		},

		get playing() {
			return $.get(playing);
		},
		settling,
		playbackTransition,
		contentView: () => contentView.current
	});

	// The original's reload closes over the zoom and fit of its render.
	const reload = $.derived(() => {
		const shownZoom = $.get(zoom),
			shownFit = $.get(fit),
			reopen = $.get(open),
			owner = $.get(connection);

		return (expired = false) => {
			if (settling.current) return;

			settling.current = true;
			$.set(operationBusy, true);

			action(async () => {
				try {
					if (current === undefined) await opening;

					const scroll = viewport.current, state = current;

					if (scroll !== null && scroll !== undefined && state !== undefined) reloadPosition = {
						type: state.info.documentType,
						left: scroll.scrollLeft * 15 / shownZoom,
						top: scroll.scrollTop * 15 / shownZoom,
						part: state.info.part,
						zoom: shownZoom,
						fit: shownFit
					};

					if (state !== undefined) {
						let retired = expired;

						if (!retired) {
							try {
								await stopPresentation?.();
							} catch(error) {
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
						$.set(doc, undefined);
						interaction.current.reset();

						if (retired) {
							// The retired engine may reject its last paint or slideshow command.
							await Promise.allSettled([playbackTask, stopped]);

							await inputQueue.current.send(() => owner.release(state.id, 'expired')).catch((error) => {
								console.warn('Office expired receiver cleanup failed.', error);
							});
						} else {
							await stopped;
							await inputQueue.current.send(() => owner.release(state.id));
						}
					}

					await reopen(!expired);
				} catch(error) {
					failRendering(error);
				} finally {
					settling.current = false;
					$.set(operationBusy, false);
					surface.current?.refresh();
				}
			});
		};
	});

	function onExpiry() {
		if (mounted && !$.get(tab).signal.aborted) $.get(reload)(true);
	}

	const play = () => {
		if (playbackTransition.current !== undefined) return playbackTask;
		if (playingNow || settling.current || viewport.current === null || viewport.current === undefined || current === undefined) return Promise.resolve();

		// Chromium grants fullscreen only while the click is handled, so the request precedes the slideshow start.
		const fullscreen = requestElementFullscreen(viewTarget);

		void fullscreen.catch(() => {
			/* awaited below */
		});

		playbackTransition.current = 'starting';
		playbackStopRequested = false;
		$.set(transitioningPlayback, true);

		const stopped = surface.current?.stop();

		const signal = $.get(tab).signal,
			requesting = $.get(request),
			sending = $.get(send);

		const operation = (async () => {
			let started = false,
				entered = false,
				committed = false;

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

					const scale = Math.min(screen.width * devicePixelRatio / size.width, screen.height * devicePixelRatio / size.height, 4096 / size.width, 4096 / size.height);

					await requesting.presentation({
						action: 'start',
						pixelWidth: Math.min(4096, Math.round(size.width * scale)),
						pixelHeight: Math.min(4096, Math.round(size.height * scale)),
						part: size.part
					});

					return true;
				});

				if (!started || cancelled()) return;

				playingNow = true;
				$.set(playing, true);
				$.set(paused, false);
				committed = true;
			} finally {
				if (!committed) {
					if (started && !signal.aborted) {
						try {
							await sending.presentation({ action: 'stop' });
						} catch(error) {
							failRendering(error);
						}
					}

					if (entered) {
						try {
							await exitElementFullscreen(viewTarget);
						} catch(error) {
							failRendering(error);
						}
					}
				}

				playbackTransition.current = undefined;

				if (mounted) {
					if (!committed) $.set(channelEpoch, $.get(channelEpoch) + 1);

					$.set(transitioningPlayback, false);
				}
			}
		})();

		playbackTask = operation;

		return operation;
	};

	const presentation = $.derived(() => $.get(documentType) === 'presentation');
	const playDisabled = $.derived(() => $.get(busy) || $.get(renderFailure) !== undefined || $.get(transitioningPlayback));

	const stop = () => {
		if (playbackTransition.current !== undefined) {
			playbackStopRequested = true;

			return playbackTask;
		}

		if (!playingNow) return Promise.resolve();

		playbackTransition.current = 'stopping';
		$.set(transitioningPlayback, true);

		const stopped = surface.current?.stop();
		const sending = $.get(send);

		const operation = (async () => {
			let nativeStopped = false;

			try {
				try {
					await stopped;
				} finally {
					try {
						const part = current.info.part;

						await sending.presentation({ action: 'stop' });
						nativeStopped = true;
						playingNow = false;

						// Slideshow navigation does not select the native preview's current slide.
						try {
							await sending.part(part);
						} catch(error) {
							failRendering(error);

							throw error;
						}
					} finally {
						await exitElementFullscreen(viewTarget);
					}
				}
			} finally {
				if (nativeStopped) {
					playingNow = false;
					$.set(playing, false);
					$.set(paused, false);
					interaction.current.focus();
				}

				playbackTransition.current = undefined;

				if (mounted) $.set(transitioningPlayback, false);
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
		$.set(operationBusy, true);

		try {
			// The outcome, including a refusal, reaches this view as a channel event.
			await inputQueue.current.send(() => $.get(connection /* reported as a channel event */).recover(id, 'user')).catch(() => {
				/* reported as a channel event */
			});
		} finally {
			settling.current = false;
			$.set(operationBusy, false);
		}
	};

	const onKey = (event) => {
		const shown = interaction.current;

		if ($.get(presenting) && (event.key === 'Tab' || event.key === 'Escape')) return;

		event.stopPropagation();

		if (!shown.isInputTarget(event.target) && event.target !== canvas.current && event.target !== viewport.current) return;

		if (playbackTransition.current !== undefined) {
			event.preventDefault();

			if (event.key === 'Escape') action(stop);

			return;
		}

		if (settling.current || $.get(renderFailure) !== undefined) {
			event.preventDefault();

			return;
		}

		if ($.get(playing)) {
			event.preventDefault();

			if (['ArrowLeft', 'ArrowUp', 'PageUp'].includes(event.key)) action(() => $.get(send).presentation({ action: 'previous' })); else if ([' ', 'ArrowRight', 'ArrowDown', 'Enter', 'PageDown'].includes(event.key)) action(() => $.get(send).presentation({ action: 'next' }));

			return;
		}

		if (event.isComposing) return;

		if ($.get(documentType) === 'presentation' && !event.ctrlKey && !event.metaKey && !event.altKey && !event.shiftKey && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) {
			event.preventDefault();
			stepPart(event.key === 'ArrowLeft' ? -1 : 1);

			return;
		}

		shown.key(event);
	};

	const hasPartTabs = $.derived(() => !$.get(playing) && ($.get(documentType) === 'spreadsheet' || $.get(documentType) === 'presentation'));
	const displayedFailure = $.derived(() => $.get(renderFailure) ?? $.get(failure));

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

		return () => {
			if (holder.current === node) holder.current = null;
		};
	};

	/** The preview layer's ref, and those of the document element and viewport containing it: Svelte attaches an element
	 * after its descendants, so the containers' refs are set from their first child, ahead of the surface's effects. */
	const ancestors = (node) => {
		const unset = [
			ref(previewLayer)(node),
			ref(documentElement)(node.parentElement),
			ref(viewport)(node.parentElement.parentElement)
		];

		return () => {
			for (const cleanup of unset) cleanup();
		};
	};

	const px = (value) => typeof value === 'number' ? `${value}px` : value;

	/** Portal the editor into the view target; removing only itself when it unmounts. */
	function portal(node) {
		viewTarget.append(node);

		return {
			destroy() {
				node.remove();
			}
		};
	}

	// The effects, created by the editor's attachment: after every element's ref is set and after the effects of the
	// view's descendants, so that, as React runs a component's effects after its refs are attached and after its
	// children's effects, the surface's effects of an update run before the view's.
	function effects() {
		// Layout effects, in the original's order.
		// The slideshow shows `viewTarget` fullscreen in place: moving a fullscreen element out of the document ends its fullscreen.
		$.user_effect(() => {
			viewMount.append(viewTarget);

			return () => {
				viewTarget.remove();
			};
		});

		$.user_effect(() => {
			viewTarget.className = `${$.get(presenting) ? css.presentationLayer : css.viewMount}`;
		});

		$.user_effect(() => {
			void $.get(docId);

			untrack(() => {
				const retained = retryScroll;

				if (retained !== undefined && viewport.current) {
					viewport.current.scrollLeft = retained.left;
					viewport.current.scrollTop = retained.top;
					retryScroll = undefined;
				}
			});
		});

		$.user_effect(() => {
			const mode = $.get(fit),
				shownPlaying = $.get(playing),
				width = $.get(fitSize).width,
				height = $.get(fitSize).height;

			void $.get(docWidth);
			void $.get(docHeight);

			untrack(() => {
				const scroll = viewport.current;

				if (!scroll || !$.get(doc) || !mode || shownPlaying || width <= 1 || height <= 1) return;

				const style = getComputedStyle(scroll);

				$.set(
					zoom,
					fitZoom(
						$.get(doc).info,
						{
							width: width - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight),
							height: height - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom)
						},
						mode
					),
					true
				);
			});
		});

		$.user_effect(() => {
			const shownZoom = $.get(zoom);

			untrack(() => {
				const scroll = viewport.current,
					anchor = zoomAnchor;

				if (scroll && anchor) {
					restoreZoomAnchor(scroll, shownZoom, anchor);
					zoomAnchor = undefined;
				}

				surface.current?.refresh();
			});
		});

		useModalLayer(editor, () => $.get(presenting), () => {
			action(stop);
		});

		// Passive effects, in the original's order.
		$.user_effect(() => {
			mounted = true;

			return () => {
				mounted = false;
				playbackStopRequested = true;
			};
		});

		$.user_effect(() => {
			const owner = $.get(connection),
				signal = $.get(tabSignal),
				opener = $.get(open);

			return untrack(() => {
				const close = owner.ownView(async () => {
					mounted = false;

					const opened = opening;

					++openingGeneration;
					playbackStopRequested = true;

					try {
						await surface.current?.stop();
					} catch(error) {
						console.warn('Office display cleanup failed.', error);
					}

					try {
						await playbackTask;
					} catch {
						/* The playback action already reports its failure. */
					}

					try {
						await exitElementFullscreen(viewTarget);
					} catch(error) {
						console.error('Office fullscreen exit failed.', error);
					}

					await inputQueue.current.send(async () => {
						const reply = await opened;

						if (typeof reply?.documentId === 'string') await owner.release(reply.documentId);
					}).catch((error) => {
						console.error('Office checkpoint release failed', error);
					});
				});

				if (close === undefined) return undefined;

				mounted = true;
				action(() => opener().catch(failRendering));

				const release = () => {
					void close();
				};

				signal.addEventListener('abort', release, { once: true });

				return () => {
					signal.removeEventListener('abort', release);
					release();
				};
			});
		});

		$.user_effect(() => {
			const owner = $.get(connection);

			return untrack(() => {
				const listener = (reply) => {
					if (reply.documentId !== current?.id) return;

					const event = reply.event;

					if (event.kind === 'lease') {
						$.set(leaseOffline, !event.connected);

						return;
					}

					if (event.kind === 'expired') {
						onExpiry();

						return;
					}

					if (event.kind === 'channel') {
						switch (event.state) {
							case 'recovering':
								$.set(reconnecting, true);
								return;

							case 'reconnected':
								$.set(reconnecting, false);
								// The Host stopped the slideshow when it replaced the channel.
								leavePlayback();
								$.set(renderStop, undefined);
								$.set(channelEpoch, $.get(channelEpoch) + 1);
								return;

							case 'paused':

							case 'unavailable':
								$.set(reconnecting, false);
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

						if (event.part !== active.info.part) update({ ...active.info, part: event.part });

						if (event.ended) action(async () => {
							await stopPresentation?.();
						});

						return;
					}

					const payload = event.payload;

					if (event.type === 0) surface.current?.invalidate(parseCallbackRectangle(payload));
					if (event.type === 33 || event.type === 50) surface.current?.headers();

					if (event.type === 13 || event.type === 14) {
						surface.current?.invalidate();
						action(() => $.get(send).info());
					}

					interaction.current.callback(event);
				};

				owner.listeners.add(listener);

				return () => {
					owner.listeners.delete(listener);
				};
			});
		});

		$.user_effect(() => {
			const target = viewTarget.ownerDocument;

			const onFullscreenChange = () => {
				const isHolder = target.fullscreenElement === viewTarget;

				$.set(occluded, isOccludedByFullscreen(viewTarget), true);

				if (holdingFullscreen && !isHolder) {
					action(async () => {
						await stopPresentation?.();
					});
				}

				holdingFullscreen = isHolder;
			};

			untrack(onFullscreenChange);
			target.addEventListener('fullscreenchange', onFullscreenChange);

			return () => {
				target.removeEventListener('fullscreenchange', onFullscreenChange);
			};
		});

		$.user_effect(() => {
			const shown = $.get(docId),
				visible = $.get(tabVisible);

			untrack(() => {
				// A hidden tab cannot show its fullscreen element; the slideshow shows in the window when the tab returns.
				if (shown === undefined || visible || !playingNow) return;

				void exitElementFullscreen(viewTarget).catch((failure) => {
					console.error('Office fullscreen exit failed.', failure);
				});
			});
		});

		$.user_effect(() => {
			void $.get(docId);

			const shownPlaying = $.get(playing);

			untrack(() => {
				if (canvas.current && shownPlaying) canvas.current.focus({ preventScroll: true });
			});
		});

		$.user_effect(() => {
			const shown = $.get(docId),
				shownPlaying = $.get(playing),
				visible = $.get(tabVisible);

			return untrack(() => {
				const scroll = viewport.current;

				if (!scroll || shown === undefined || shownPlaying || !visible) return undefined;

				return bindPinchZoom(
					scroll,
					() => ({
						zoom: $.get(zoom),
						enabled: !settling.current && playbackTransition.current === undefined
					}),
					(next, anchor) => {
						floating.current.show();
						floating.current.scheduleHide();
						zoomAnchor = anchor;
						$.set(fit, undefined);
						$.set(zoom, next, true);
					}
				);
			});
		});

		$.user_effect(() => {
			const shown = $.get(docId),
				shownPlaying = $.get(playing),
				visible = $.get(tabVisible),
				signal = $.get(tabSignal),
				failed = $.get(renderFailure);

			return untrack(() => {
				const scroll = viewport.current,
					target = canvas.current;

				if (!scroll || !target || shown === undefined || shownPlaying || !visible || failed !== undefined) return undefined;

				return bindTouchSelection(
					scroll,
					{
						target,
						enabled: () => !signal.aborted && !settling.current && playbackTransition.current === undefined,
						pointer: (touch, type) => {
							interaction.current.pointer(
								{
									currentTarget: target,
									clientX: touch.clientX,
									clientY: touch.clientY,
									detail: 1,
									buttons: 1,
									shiftKey: false,
									ctrlKey: false,
									metaKey: false,
									altKey: false,
									preventDefault: () => {}
								},
								type
							);
						},

						release: () => {
							// Document release owns held input after unmount or tab abort.
							if (mounted && !signal.aborted) interaction.current.cancelPointer();
						}
					},
					{ holdMs: 450, movementTolerance: 8 }
				);
			});
		});

		$.user_effect(() => {
			const shown = $.get(docId),
				type = $.get(documentType),
				shownPlaying = $.get(playing),
				visible = $.get(tabVisible);

			void $.get(send);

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

				return () => {
					scroll.removeEventListener('wheel', navigate);
				};
			});
		});

		$.user_effect(() => {
			void $.get(docWidth);
			void $.get(docHeight);

			untrack(() => {
				surface.current?.refresh();
			});
		});

		$.user_effect(() => {
			const actions = $.get(tabActions),
				refresh = $.get(reload);

			return untrack(() => actions.bindCommands({ refresh }));
		});

		$.user_effect(() => {
			const register = $.get(registerPresentation),
				id = $.get(tabId),
				shownPresentation = $.get(presentation),
				shownPlaying = $.get(playing);

			const disabled = $.get(playDisabled);

			return untrack(() => {
				if (!shownPresentation || shownPlaying) return undefined;

				return register?.(id, {
					disabled,
					play: () => {
						action(play);
					}
				});
			});
		});
	}

	var fragment_1 = root_12();
	var div = $.first_child(fragment_1);

	$.attach(div, () => (node) => {
		viewMount = node;
	});

	var node_1 = $.sibling(div);

	{
		var consequent_15 = ($$anchor) => {
			var div_1 = root_11();
			var node_2 = $.child(div_1);

			{
				var consequent_3 = ($$anchor) => {
					var div_2 = root_1();
					var text = $.child(div_2);
					var node_3 = $.sibling(text);

					{
						var consequent = ($$anchor) => {
							button($$anchor, () => 'retry', () => () => $.get(open)());
						};

						$.if(node_3, ($$render) => {
							if ($.get(doc) === undefined) $$render(consequent);
						});
					}

					var node_4 = $.sibling(node_3, 2);

					{
						var consequent_1 = ($$anchor) => {
							button($$anchor, () => 'reconnect', () => reconnect);
						};

						$.if(node_4, ($$render) => {
							if ($.get(doc) !== undefined && $.get(renderStop)?.kind === 'paused') $$render(consequent_1);
						});
					}

					var node_5 = $.sibling(node_4, 2);

					{
						var consequent_2 = ($$anchor) => {
							var span = root();
							var text_1 = $.only_child(span, true);

							$.template_effect(($0) => $.set_text(text_1, $0), [() => t('failure', { message: $.get(failure) })]);
							$.append($$anchor, span);
						};

						$.if(node_5, ($$render) => {
							if ($.get(renderFailure) !== undefined && $.get(failure) !== undefined) $$render(consequent_2);
						});
					}

					$.reset(div_2);

					$.template_effect(
						($0) => {
							$.set_class(div_2, 1, $.clsx(css.error));
							$.set_text(text, `${$0 ?? ''} `);
						},
						[
							() => t($.get(renderStop)?.kind === 'paused' ? 'channelPaused' : 'failure', { message: $.get(displayedFailure) })
						]
					);

					$.append($$anchor, div_2);
				};

				$.if(node_2, ($$render) => {
					if ($.get(displayedFailure) !== undefined) $$render(consequent_3);
				});
			}

			var node_6 = $.sibling(node_2, 2);

			{
				var consequent_4 = ($$anchor) => {
					var div_3 = root_2();
					var text_2 = $.only_child(div_3, true);

					$.template_effect(
						($0) => {
							$.set_class(div_3, 1, $.clsx(css.notice));
							$.set_text(text_2, $0);
						},
						[() => t('reconnecting')]
					);

					$.append($$anchor, div_3);
				};

				$.if(node_6, ($$render) => {
					if (($.get(reconnecting) || $.get(leaseOffline)) && $.get(displayedFailure) === undefined) $$render(consequent_4);
				});
			}

			var node_7 = $.sibling(node_6, 2);

			{
				var consequent_5 = ($$anchor) => {
					var div_4 = root_2();
					var text_3 = $.only_child(div_4, true);

					$.template_effect(
						($0) => {
							$.set_class(div_4, 1, $.clsx(css.notice));
							$.set_text(text_3, $0);
						},
						[() => t('waitingForFrames')]
					);

					$.append($$anchor, div_4);
				};

				$.if(node_7, ($$render) => {
					if ($.get(waitingForFrames) && $.get(displayedFailure) === undefined) $$render(consequent_5);
				});
			}

			var node_8 = $.sibling(node_7, 2);

			{
				var consequent_7 = ($$anchor) => {
					var fragment_4 = $.comment();
					var node_9 = $.first_child(fragment_4);

					{
						var consequent_6 = ($$anchor) => {
							var div_5 = root_3();
							var node_10 = $.child(div_5);

							StateDot(node_10, { state: 'ongoing', size: 28 });

							var span_1 = $.sibling(node_10, 2);
							var text_4 = $.only_child(span_1, true);

							$.reset(div_5);

							$.template_effect(
								($0) => {
									$.set_class(div_5, 1, $.clsx(css.opening));
									$.set_text(text_4, $0);
								},
								[
									() => t($.get(loadingStage) === undefined
										? 'loading'
										: $.get(loadingStage) === 'fonts'
											? 'loadingFonts'
											: $.get(loadingStage) === 'engine' ? 'loadingEngine' : 'loadingDocument')
								]
							);

							$.append($$anchor, div_5);
						};

						$.if(node_9, ($$render) => {
							if ($.get(displayedFailure) === undefined) $$render(consequent_6);
						});
					}

					$.append($$anchor, fragment_4);
				};

				var alternate = ($$anchor) => {
					var div_6 = root_10();
					var node_11 = $.child(div_6);

					{
						var consequent_8 = ($$anchor) => {
							var div_7 = root_4();
							var node_12 = $.child(div_7);

							StateDot(node_12, { state: 'ongoing', size: 28 });

							var span_2 = $.sibling(node_12, 2);
							var text_5 = $.only_child(span_2, true);

							$.reset(div_7);

							$.template_effect(
								($0) => {
									$.set_class(div_7, 1, $.clsx(css.painting));
									$.set_text(text_5, $0);
								},
								[() => t('loadingPaint')]
							);

							$.append($$anchor, div_7);
						};

						$.if(node_11, ($$render) => {
							if ($.get(pagination).length === 0 && $.get(initialPaint) && $.get(displayedFailure) === undefined && !$.get(waitingForFrames)) $$render(consequent_8);
						});
					}

					var node_13 = $.sibling(node_11, 2);

					{
						var consequent_9 = ($$anchor) => {
							var fragment_5 = root_5();
							var button_1 = $.first_child(fragment_5);
							var div_8 = $.sibling(button_1, 2);
							var div_9 = $.child(div_8);

							$.attach(div_9, () => ref(columnHeaders));
							$.reset(div_8);

							var div_10 = $.sibling(div_8, 2);
							var div_11 = $.child(div_10);

							$.attach(div_11, () => ref(rowHeaders));
							$.reset(div_10);

							$.template_effect(
								($0) => {
									$.set_class(button_1, 1, $.clsx(css.headerCorner));
									$.set_attribute(button_1, 'aria-label', $0);
									$.set_class(div_8, 1, $.clsx(css.columnHeaders));
									$.set_class(div_10, 1, $.clsx(css.rowHeaders));
								},
								[() => t('selectSheet')]
							);

							$.delegated('click', button_1, () => {
								interaction.current.selectHeader();
							});

							$.delegated('click', div_8, (event) => {
								interaction.current.headerClick(event);
							});

							$.delegated('click', div_10, (event) => {
								interaction.current.headerClick(event);
							});

							$.append($$anchor, fragment_5);
						};

						$.if(node_13, ($$render) => {
							if ($.get(doc).info.documentType === 'spreadsheet' && !$.get(playing)) $$render(consequent_9);
						});
					}

					var div_12 = $.sibling(node_13, 2);
					var div_13 = $.child(div_12);
					let styles;
					var div_14 = $.child(div_13);

					$.attach(div_14, () => ancestors);

					var node_14 = $.sibling(div_14, 2);

					{
						var consequent_10 = ($$anchor) => {
							var fragment_6 = $.comment();
							var node_15 = $.first_child(fragment_6);

							$.each(node_15, 17, () => $.get(pagination).filter((page) => $.get(initialPaint) && !$.get(readyPages).has(page.index) && (page.part === undefined || page.part === $.get(doc).info.part)), (page) => page.index, ($$anchor, page) => {
								var div_15 = root_4();
								let styles_1;
								var node_16 = $.child(div_15);

								StateDot(node_16, { state: 'ongoing', size: 28 });

								var span_3 = $.sibling(node_16, 2);
								var text_6 = $.only_child(span_3, true);

								$.reset(div_15);

								$.template_effect(
									($0, $1, $2, $3, $4) => {
										$.set_class(div_15, 1, $.clsx(css.pageLoading));
										$.set_attribute(div_15, 'data-office-page-loading', $.get(page).index);
										styles_1 = $.set_style(div_15, '', styles_1, { left: $0, top: $1, width: $2, height: $3 });
										$.set_text(text_6, $4);
									},
									[
										() => px($.get(page).x * $.get(zoom) / 15),
										() => px($.get(page).y * $.get(zoom) / 15),
										() => px($.get(page).width * $.get(zoom) / 15),
										() => px($.get(page).height * $.get(zoom) / 15),
										() => t('loadingPaint')
									]
								);

								$.append($$anchor, div_15);
							});

							$.append($$anchor, fragment_6);
						};

						$.if(node_14, ($$render) => {
							if (!$.get(playing) && $.get(displayedFailure) === undefined && !$.get(waitingForFrames)) $$render(consequent_10);
						});
					}

					var div_16 = $.sibling(node_14, 2);
					let styles_2;
					var node_17 = $.child(div_16);

					{
						let $0 = $.derived(() => $.get(transitioningPlayback) || $.get(leaseOffline));
						let $1 = $.derived(() => $.get(renderFailure) !== undefined);
						let $2 = $.derived(() => $.get(tabVisible) && !$.get(occluded));

						DocumentSurface(node_17, {
							get document() {
								return $.get(doc);
							},

							get connection() {
								return $.get(connection);
							},

							get channelEpoch() {
								return $.get(channelEpoch);
							},

							get playing() {
								return $.get(playing);
							},

							get suspended() {
								return $.get($0);
							},

							get failed() {
								return $.get($1);
							},

							get visible() {
								return $.get($2);
							},

							get zoom() {
								return $.get(zoom);
							},

							get viewport() {
								return viewport;
							},

							get documentElement() {
								return documentElement;
							},

							get previewLayer() {
								return previewLayer;
							},

							get rows() {
								return rowHeaders;
							},

							get columns() {
								return columnHeaders;
							},

							get contentView() {
								return contentView;
							},

							get controls() {
								return surface;
							},

							get send() {
								return $.get(send);
							},

							get paint() {
								return $.get(paint);
							},
							failure: failRendering,
							waiting: (value) => {
								$.set(waitingForFrames, value, true);
							},

							initial: (value) => {
								$.set(initialPaint, value, true);
							},
							pageReady,
							size: measureSize,
							get t() {
								return $$props.t;
							}
						});
					}

					var node_18 = $.sibling(node_17, 2);

					$.key(node_18, () => $.get(playing), ($$anchor) => {
						var canvas_1 = root_6();
						let styles_3;

						$.attach(canvas_1, () => ref(canvas));

						$.template_effect(
							($0) => {
								$.set_class(canvas_1, 1, $.clsx(css.canvas));
								$.set_attribute(canvas_1, 'data-waiting', $.get(playing) && $.get(waitingForFrames) || undefined);
								$.set_attribute(canvas_1, 'aria-label', $0);
								styles_3 = $.set_style(canvas_1, '', styles_3, { cursor: interaction.current.cursor });
							},
							[() => t('editor')]
						);

						$.delegated('pointerdown', canvas_1, (event) => {
							if (event.pointerType !== 'touch') event.currentTarget.setPointerCapture(event.pointerId);
						});

						$.event('pointercancel', canvas_1, (event) => {
							if (event.pointerType !== 'touch') interaction.current.cancelPointer();
						});

						$.event('lostpointercapture', canvas_1, (event) => {
							if (event.pointerType !== 'touch') interaction.current.cancelPointer();
						});

						$.delegated('mousedown', canvas_1, (event) => {
							interaction.current.pointer(event, 0);
						});

						$.delegated('mouseup', canvas_1, (event) => {
							if ($.get(playing)) action(() => $.get(send).presentation({ action: 'next' })); else interaction.current.pointer(event, 1);
						});

						$.delegated('mousemove', canvas_1, (event) => {
							interaction.current.pointer(event, 2);
						});

						$.append($$anchor, canvas_1);
					});

					$.reset(div_16);

					var node_19 = $.sibling(div_16, 2);

					{
						var consequent_11 = ($$anchor) => {
							var div_17 = root_8();

							$.each(div_17, 21, () => pageGaps($.get(pagination)), (gap) => gap.key, ($$anchor, gap) => {
								var div_18 = root_7();
								let styles_4;

								$.template_effect(() => {
									$.set_class(div_18, 1, $.clsx(css.pageGap));

									styles_4 = $.set_style(div_18, '', styles_4, {
										top: `calc(${$.get(gap).top ?? ''}px * var(--office-content-scale))`,
										height: `calc(${$.get(gap).height ?? ''}px * var(--office-content-scale))`
									});
								});

								$.append($$anchor, div_18);
							});

							$.reset(div_17);
							$.template_effect(() => $.set_class(div_17, 1, $.clsx(css.pageGaps)));
							$.append($$anchor, div_17);
						};

						$.if(node_19, ($$render) => {
							if (!$.get(playing) && $.get(doc).info.documentType === 'text') $$render(consequent_11);
						});
					}

					var div_19 = $.sibling(node_19, 2);
					let styles_5;
					var node_20 = $.child(div_19);

					PreviewOverlay(node_20, {
						get interaction() {
							return interaction.current;
						},

						get t() {
							return $$props.t;
						}
					});

					$.reset(div_19);
					$.reset(div_13);
					$.reset(div_12);

					var node_21 = $.sibling(div_12, 2);

					{
						var consequent_12 = ($$anchor) => {
							{
								let $0 = $.derived(() => ({
									controls: t('viewControls'),
									menu: t('zoom'),
									out: t('zoomOut'),
									into: t('zoomIn'),
									value: (percent) => t('zoomValue', { percent })
								}));

								let $1 = $.derived(() => $.get(doc).info.documentType === 'spreadsheet'
									? undefined
									: {
										label: t($.get(doc).info.documentType === 'text' ? 'fitWidth' : 'fitPage'),
										selected: $.get(fit) !== undefined,
										onSelect: () => {
											if (!settling.current) $.set(fit, $.get(doc).info.documentType === 'text' ? 'width' : 'page', true);
										}
									});

								ZoomControls($$anchor, {
									get className() {
										return css.viewControls;
									},

									get zoom() {
										return $.get(zoom);
									},

									get visible() {
										return floating.current.visible;
									},

									get labels() {
										return $.get($0);
									},

									get fit() {
										return $.get($1);
									},

									onZoom: (value) => {
										if (!settling.current) {
											$.set(fit, undefined);
											$.set(zoom, value, true);
										}
									},

									get onActiveChange() {
										return floating.current.onActiveChange;
									}
								});
							}
						};

						$.if(node_21, ($$render) => {
							if (!$.get(playing)) $$render(consequent_12);
						});
					}

					var node_22 = $.sibling(node_21, 2);

					{
						var consequent_13 = ($$anchor) => {
							var div_20 = root_9();
							var node_23 = $.child(div_20);

							button(node_23, () => 'previous', () => () => $.get(send).presentation({ action: 'previous' }));

							var node_24 = $.sibling(node_23, 2);

							button(node_24, () => 'next', () => () => $.get(send).presentation({ action: 'next' }));

							var node_25 = $.sibling(node_24, 2);

							button(node_25, () => $.get(paused) ? 'resume' : 'pause', () => async () => {
								await $.get(send).presentation({ action: 'pause', paused: !$.get(paused) });
								$.set(paused, !$.get(paused));
							});

							var node_26 = $.sibling(node_25, 2);

							button(node_26, () => 'stop', () => stop);
							$.reset(div_20);
							$.attach(div_20, () => ref(playbackControls));

							$.template_effect(
								($0) => {
									$.set_class(div_20, 1, $.clsx(css.playbackControls));
									$.set_attribute(div_20, 'aria-label', $0);
									$.set_attribute(div_20, 'data-visible', floating.current.visible);
								},
								[() => t('playbackControls')]
							);

							$.event('pointerenter', div_20, () => {
								floating.current.onActiveChange(true);
							});

							$.event('pointerleave', div_20, (event) => {
								if (!event.currentTarget.contains(globalThis.document.activeElement)) floating.current.onActiveChange(false);
							});

							$.event(
								'focus',
								div_20,
								() => {
									floating.current.onActiveChange(true);
								},
								true
							);

							$.event(
								'blur',
								div_20,
								(event) => {
									if (!event.currentTarget.contains(event.relatedTarget) && !event.currentTarget.matches(':hover')) floating.current.onActiveChange(false);
								},
								true
							);

							$.append($$anchor, div_20);
						};

						$.if(node_22, ($$render) => {
							if ($.get(playing)) $$render(consequent_13);
						});
					}

					$.reset(div_6);

					$.template_effect(
						($0, $1, $2, $3) => {
							$.set_class(div_6, 1, `${css.documentArea ?? ''} ${($.get(doc).info.documentType === 'spreadsheet' && !$.get(playing) ? css.sheet : '') ?? ''}`);
							$.set_attribute(div_6, 'id', $.get(hasPartTabs) ? partPanelId : undefined);
							$.set_attribute(div_6, 'role', $.get(hasPartTabs) ? 'tabpanel' : undefined);

							$.set_attribute(div_6, 'aria-labelledby', $.get(hasPartTabs)
								? `${partPanelId}-sheet-${$.get(doc).info.part}`
								: undefined);

							$.set_class(div_12, 1, `${css.viewport ?? ''} ${($.get(doc).info.documentType === 'presentation' && !$.get(playing) ? css.slideViewport : '') ?? ''}`);
							$.set_attribute(div_12, 'tabindex', $.get(doc).info.documentType === 'presentation' && !$.get(playing) ? 0 : undefined);
							$.set_class(div_13, 1, $.clsx(css.document));
							styles = $.set_style(div_13, '', styles, { width: $0, height: $1 });
							$.set_class(div_14, 1, $.clsx(css.pagePreviews));
							$.set_attribute(div_14, 'hidden', $.get(playing));
							$.set_class(div_16, 1, $.clsx(css.surface));
							$.set_attribute(div_16, 'hidden', !$.get(tabVisible) || $.get(occluded));
							styles_2 = $.set_style(div_16, '', styles_2, { width: $2, height: $3 });
							styles_5 = $.set_style(div_19, '', styles_5, { opacity: $.get(initialPaint) && !$.get(playing) ? 0 : 1 });
						},
						[
							() => px($.get(playing)
								? '100%'
								: Math.max(1, $.get(doc).info.width * $.get(zoom) / 15)),

							() => px($.get(playing)
								? '100%'
								: Math.max(1, $.get(doc).info.height * $.get(zoom) / 15)),

							() => px($.get(playing)
								? '100%'
								: Math.min($.get(viewportSize).width, $.get(doc).info.width * $.get(zoom) / 15)),

							() => px($.get(playing)
								? '100%'
								: Math.min($.get(viewportSize).height, $.get(doc).info.height * $.get(zoom) / 15))
						]
					);

					$.delegated('pointermove', div_6, (event) => {
						const controls = playbackControls.current;

						// Replaced playback icons can detach before their pointer-leave event reaches the handler.
						if (controls !== null && controls !== undefined) floating.current.onActiveChange(event.target instanceof Node && controls.contains(event.target) || controls.contains(globalThis.document.activeElement));

						floating.current.onPointerMove(event);
					});

					$.event('pointerleave', div_6, () => {
						floating.current.onPointerLeave();
					});

					$.delegated('pointerdown', div_12, (event) => {
						if ($.get(doc).info.documentType === 'presentation' && !$.get(playing)) event.currentTarget.focus({ preventScroll: true });
					});

					$.append($$anchor, div_6);
				};

				$.if(node_8, ($$render) => {
					if ($.get(doc) === undefined) $$render(consequent_7); else $$render(alternate, -1);
				});
			}

			var node_27 = $.sibling(node_8, 2);

			{
				var consequent_14 = ($$anchor) => {
					{
						let $0 = $.derived(() => t($.get(doc).info.documentType === 'spreadsheet' ? 'sheet' : 'slide'));
						let $1 = $.derived(() => t($.get(doc).info.documentType === 'spreadsheet' ? 'sheetList' : 'slideList'));

						SheetTabs($$anchor, {
							get parts() {
								return $.get(doc).info.parts;
							},

							get selected() {
								return $.get(doc).info.part;
							},

							get panelId() {
								return partPanelId;
							},

							get label() {
								return $.get($0);
							},

							get listLabel() {
								return $.get($1);
							},
							onSelect: selectPart
						});
					}
				};

				$.if(node_27, ($$render) => {
					if ($.get(hasPartTabs)) $$render(consequent_14);
				});
			}

			$.reset(div_1);
			$.action(div_1, ($$node) => portal?.($$node));
			$.attach(div_1, () => ref(editor));
			$.attach(div_1, () => effects);

			$.template_effect(
				($0) => {
					$.set_class(div_1, 1, `${css.editor ?? ''} ${($.get(playing) ? css.playing : '') ?? ''}`);
					$.set_attribute(div_1, 'role', $.get(presenting) ? 'dialog' : undefined);
					$.set_attribute(div_1, 'aria-modal', $.get(presenting) ? true : undefined);
					$.set_attribute(div_1, 'aria-label', $0);
				},
				[() => $.get(presenting) ? t('playbackControls') : undefined]
			);

			$.delegated('keydown', div_1, onKey);
			$.append($$anchor, div_1);
		};

		$.if(node_1, ($$render) => {
			if (true) $$render(consequent_15);
		});
	}

	$.template_effect(() => $.set_class(div, 1, $.clsx(css.viewMount)));
	$.append($$anchor, fragment_1);
	$.pop();
}

$.delegate([
	'keydown',
	'pointermove',
	'click',
	'pointerdown',
	'mousedown',
	'mouseup',
	'mousemove'
]);