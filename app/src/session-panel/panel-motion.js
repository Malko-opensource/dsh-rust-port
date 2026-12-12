// Plain logic of packages/client/ui-session-panel/src/client/SessionPanel.tsx @ 841f76d: the panel's entrance and exit
// decision and the section drag helpers.

/** The half of a section the pointer is over, which is the side a dropped section lands on. */
export function sectionHalf(event) {
  const rect = event.currentTarget.getBoundingClientRect();
  return event.clientY < rect.top + rect.height / 2 ? 'before' : 'after';
}

/**
 * Whether the reader can move a section: at least two of the sections that show have a drag handle. With one, every
 * place it could land is the place it has, since a section always lands after Environment. CSS hides a section whose
 * body rendered nothing, so the answer is read from the page.
 * @param head - a section's title row.
 * @returns whether a drag can change the order.
 */
export function canReorder(head) {
  const panel = head.closest('[data-session-panel]');
  if (panel === null) return false;
  let movable = 0;
  for (const section of panel.querySelectorAll('[data-session-panel-section]')) {
    if (section.querySelector('[data-session-panel-grip]') !== null && getComputedStyle(section).display !== 'none') movable += 1;
  }
  return movable >= 2;
}

/**
 * Decide the motion for a change in what the panel shows. The panel plays its entrance or exit only when the reader's
 * press shows or hides it: the toggle, or a press that closes the overlay. A change in the room to dock shows or hides
 * the panel at once. Nothing plays for a reader who asked for reduced motion.
 * @param motion - what the panel showed at its last render: {presentation, fits, phase?, leaving?}.
 * @param presentation - how the panel shows now.
 * @param fits - whether the panel has room to dock now.
 * @param reducedMotion - whether the reader asks for reduced motion now.
 * @returns the state for this render.
 */
export function motionAfter(motion, presentation, fits, reducedMotion) {
  const before = motion.presentation;
  if ((before === 'hidden') === (presentation === 'hidden')) return { ...motion, presentation, fits };
  if (motion.fits !== fits || reducedMotion) return { presentation, fits };
  return before === 'hidden' ? { presentation, fits, phase: 'enter' } : { presentation, fits, phase: 'exit', leaving: before };
}
