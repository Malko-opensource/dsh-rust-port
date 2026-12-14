// Port of client-ui-office-frame-forwarding/src/client/primitives/use-floating-toolbar.ts: pointer, focus, and menu
// visibility shared by document preview toolbars. `useFloatingToolbar` becomes `createFloatingToolbar`, called during
// component initialization; its handlers keep one identity for the component's lifetime, as the original's callbacks do.
import { rendered } from '../shared/rendered.svelte.js';

/**
 * Reveal a toolbar near the bottom of its document region and retain active controls.
 * @returns {{readonly current: {visible: boolean, show(): void, scheduleHide(): void, clearHide(): void,
 *   onActiveChange(active: boolean): void, onPointerMove(event: PointerEvent): void, onPointerLeave(): void}}} as the last
 *   flush shows it (rendered.svelte.js).
 */
export function createFloatingToolbar() {
  let visible = $state(false);
  let timer;
  let inRevealZone = false;
  let active = false;
  const clearHide = () => {
    clearTimeout(timer);
    timer = undefined;
  };
  const show = () => {
    clearHide();
    visible = true;
  };
  const scheduleHide = () => {
    clearHide();
    if (inRevealZone || active) return;
    timer = setTimeout(() => {
      timer = undefined;
      visible = false;
    }, 420);
  };
  const onActiveChange = (value) => {
    active = value;
    if (value) show();
    else scheduleHide();
  };
  const onPointerMove = (event) => {
    inRevealZone = event.pointerType === 'mouse'
      && event.clientY >= event.currentTarget.getBoundingClientRect().bottom - 72;
    if (inRevealZone) show();
    else scheduleHide();
  };
  const onPointerLeave = () => {
    inRevealZone = false;
    scheduleHide();
  };
  $effect(() => clearHide);
  return rendered(() => ({ visible, show, scheduleHide, clearHide, onActiveChange, onPointerMove, onPointerLeave }));
}
