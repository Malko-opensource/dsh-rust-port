// Port of client-ui-office-frame-forwarding/src/client/usePreviewInteraction.tsx: read-only selection, navigation and
// copying. `usePreviewInteraction` becomes `createPreviewInteraction`, called during component initialization; its
// overlay is PreviewOverlay.svelte, given the current result.
import { rendered } from '../shared/rendered.svelte.js';
import { copyOfficeSelection, createOfficeSelection, selectionNavigationKeys } from './office-selection.svelte.js';

/**
 * Bind selection and rich copying to the read-only textarea, canvas and viewport.
 * @param context - the interaction context (OfficeInteractionContext), an object whose properties read the owner's
 *   current values.
 * @returns {{readonly current: object}} selection controls that never submit document mutations, as the last flush shows
 *   them (rendered.svelte.js): the selection's result (office-selection.svelte.js) with `focus`, `isInputTarget`, `key`,
 *   `copy` (the textarea's copy handler), `inputShown` (whether the original renders its textarea) and `input`, the
 *   {current} textarea the overlay binds.
 */
export function createPreviewInteraction(context) {
  const input = { current: null };
  const focus = () => { input.current?.focus({ preventScroll: true }); };
  const selection = createOfficeSelection(context, focus);
  const isInputTarget = (target) => target === input.current;
  return rendered(() => {
    const { documentType, send, request, action, inputQueue, playing, settling, renderFailure } = context;
    const shown = selection.current;
    return {
      ...shown, focus, isInputTarget, input,
      key: (event) => {
        if (settling.current || playing || renderFailure !== undefined) return;
        const modifier = event.ctrlKey || event.metaKey;
        if (modifier && event.key.toLowerCase() === 'a') {
          event.preventDefault();
          action(() => send.command({ command: 'SelectAll', arguments: {} }));
          return;
        }
        if (modifier && event.key.toLowerCase() === 'c') {
          event.preventDefault();
          action(() => inputQueue.current.send(() => copyOfficeSelection(request)));
          return;
        }
        const key = selectionNavigationKeys[event.key];
        if (key === undefined) return;
        event.preventDefault();
        action(() => send.input({ op: 'key', type: 0, character: 0,
          key: event.key === 'Escape' ? key : key | (event.shiftKey ? 4096 : 0) | (modifier ? 8192 : 0) | (event.altKey ? 16384 : 0) }));
      },
      copy: (event) => {
        event.preventDefault();
        if (!settling.current && renderFailure === undefined)
          action(() => inputQueue.current.send(() => copyOfficeSelection(request)));
      },
      inputShown: documentType !== undefined && !playing,
    };
  });
}
