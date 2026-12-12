// Port of client-ui-office-frame-forwarding/src/client/useOfficeSelection.tsx: native selection geometry and gestures of a
// read-only document. `useOfficeSelection` becomes `createOfficeSelection`, called during component initialization;
// its overlay is SelectionOverlay.svelte, given the current result.
import { rendered } from '../shared/rendered.svelte.js';
import { parseCallbackRectangle, parseCellCursor, parseGraphicSelection } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/selection.js';
import { contentPoint } from '../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/content-view.js';

/** Navigation keys accepted by a read-only native document. */
export const selectionNavigationKeys = {
  ArrowDown: 1024, ArrowUp: 1025, ArrowLeft: 1026, ArrowRight: 1027,
  Home: 1028, End: 1029, PageUp: 1030, PageDown: 1031, Escape: 1281, Tab: 1282,
};

/**
 * Bind native selection callbacks and gestures; plain read-only drags replace an existing range.
 * @param context - the interaction context (OfficeInteractionContext), an object whose properties read the owner's
 *   current values (documentType, t, request, send, inputQueue, busy, action, failAction, renderFailure, playing,
 *   settling, playbackTransition, contentView).
 * @param focus - Focus the preview keyboard target without scrolling.
 * @returns {{readonly current: object}} the selection geometry, overlay state and gesture handlers as the last flush shows
 *   them (rendered.svelte.js): as the original's handlers use the context and selection of their render, each result's
 *   handlers use the context values and selection it was made with; refs (`.current`) are read when used.
 */
export function createOfficeSelection(context, focus) {
  let selection = $state.raw([]);
  let cellCursor = $state.raw();
  let graphicSelection = $state.raw();
  let pointerStyle = $state('default');
  let pressed;
  const callback = (event) => {
    const payload = event.payload ?? '';
    if (event.type === 17) cellCursor = parseCellCursor(payload);
    if (event.type === 6) graphicSelection = parseGraphicSelection(payload);
    if (event.type === 2) selection = payload.split(';').map(parseCallbackRectangle).filter((value) => value !== undefined);
    if (event.type === 18) pointerStyle = payload;
  };
  const reset = () => {
    pressed = undefined;
    cellCursor = undefined; graphicSelection = undefined; selection = [];
  };
  return rendered(() => {
    const { documentType, request, send, inputQueue, busy, action, failAction, renderFailure,
      playing, settling, playbackTransition, contentView } = context;
    const shown = selection;
    const command = (command, arguments_ = {}) => send.command({ command, arguments: arguments_ });
    const pointer = (event, type) => {
      if (settling.current || playbackTransition.current !== undefined || renderFailure !== undefined) return;
      if (playing) {
        if (type === 1) action(() => send.presentation({ action: 'next' }));
        return;
      }
      event.preventDefault();
      if (type === 0) focus();
      const bounds = event.currentTarget.getBoundingClientRect(), view = contentView();
      if (view === undefined) return;
      const point = contentPoint(view, bounds, event.clientX, event.clientY);
      const held = pressed;
      if (type === 1 && held === undefined) return;
      const value = {
        op: 'mouse',
        type,
        x: Math.max(0, Math.round(point.x)),
        y: Math.max(0, Math.round(point.y)),
        count: Math.min(3, event.detail || 1),
        buttons: type !== 0 && held !== undefined ? held.buttons
          : (event.buttons & 1) | ((event.buttons & 2) << 1) | ((event.buttons & 4) >> 1),
        modifiers: (event.shiftKey ? 4096 : 0) | (event.ctrlKey || event.metaKey ? 8192 : 0) | (event.altKey ? 16384 : 0),
      };
      if (type === 0 || (type === 2 && held !== undefined)) pressed = value;
      if (type === 1) pressed = undefined;
      if (type === 2)
        inputQueue.current.move(() => request.input(value), failAction);
      else if (type === 0 && value.buttons === 1 && value.count === 1 && value.modifiers === 0
        && shown.some(rectangle => (documentType === 'text' || value.x >= rectangle.x)
          && value.x < rectangle.x + rectangle.width
          && value.y >= rectangle.y && value.y < rectangle.y + rectangle.height)) {
        // Writer also snaps a press in the left indent to the first character of the selected line.
        action(() => inputQueue.current.send(async () => {
          await request.input(value);
          await request.input({ ...value, type: 1 });
          await request.input(value);
        }));
      } else action(() => send.input(value));
    };
    const cancelPointer = () => {
      const held = pressed;
      pressed = undefined;
      if (held !== undefined && !settling.current && renderFailure === undefined)
        action(() => send.input({ ...held, type: 1 }));
    };
    const selectHeader = (range) => {
      if (busy || settling.current || renderFailure !== undefined) return;
      action(() => range === undefined ? inputQueue.current.send(async () => {
        // Calc may select the current data region first; a second native SelectAll selects the sheet.
        await request.command({ command: 'SelectAll', arguments: {} });
        await request.command({ command: 'SelectAll', arguments: {} });
      }) : command('GoToCell', { ToPoint: { type: 'string', value: range } }));
      focus();
    };
    const headerClick = (event) => {
      const target = event.target;
      if (target instanceof HTMLButtonElement && target.dataset.range !== undefined) selectHeader(target.dataset.range);
    };
    const editingPointer = pointerStyle === 'move' || pointerStyle === 'grab' || pointerStyle === 'grabbing' || pointerStyle.endsWith('-resize');
    return {
      callback, pointer, cancelPointer, selectHeader, headerClick, reset,
      cursor: playing || editingPointer ? 'default' : pointerStyle,
      selection: shown, cellCursor, graphicSelection,
      /** Whether the original renders its selection layer (its `overlay` is not null). */
      overlayShown: documentType !== undefined && !playing,
    };
  });
}

/**
 * Copy the native selection with plain text and HTML formatting.
 * @param request - Request function called inside the owner's ordered input queue.
 * @returns Completion of the clipboard write.
 */
export async function copyOfficeSelection(request) {
  const [plain, html] = await Promise.all([
    request.selection('text/plain;charset=utf-8'), request.selection('text/html'),
  ]);
  await navigator.clipboard.write([new ClipboardItem({
    'text/plain': new Blob([plain.text], { type: 'text/plain' }),
    'text/html': new Blob([html.text], { type: 'text/html' }),
  })]);
}
