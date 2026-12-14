// Private coordination shared only by opted-in HoverCards inside one mounted HoverCardGroup.
export const hoverCardGroup = Symbol('HoverCardGroupContext');

/**
 * The group state of the original HoverCardGroup. React delivers pointer events from a card's portal to the
 * group container through the component tree; a Svelte portal is outside the container's DOM, so cards forward
 * their portal's pointerover/pointerout capture events to `pointerOver`/`pointerOut`.
 * @param container - getter for the physical list container.
 */
export function createHoverCardGroup(container) {
  let pointer = 'outside';
  let warm = false;
  let active = null;
  const group = {
    isWarm: () => warm,
    enter: (overCard) => {
      pointer = overCard ? 'card' : 'list';
      if (overCard) warm = true;
    },
    leave: () => {
      pointer = 'outside';
      // A displayed card owns the grace across the gap; its release ends an outside visit.
      if (active === null) warm = false;
    },
    containsCard: target => target instanceof Node && active !== null && active.element.contains(target),
    shown: (owner, dismiss, element) => {
      // Keyboard focus can replace the portal under the pointer without a pointer-out event.
      if (pointer === 'card') { pointer = 'outside'; warm = false; }
      if (pointer === 'list') warm = true;
      const previous = active;
      active = { owner, dismiss, element };
      if (previous !== null && previous.owner !== owner) previous.dismiss();
    },
    release: (owner) => {
      if (active?.owner !== owner) return;
      active = null;
      if (pointer !== 'list') { pointer = 'outside'; warm = false; }
    },
    pointerOver(event) {
      const root = container();
      const overCard = group.containsCard(event.target);
      if (root?.contains(event.target) || overCard) group.enter(overCard);
    },
    pointerOut(event) {
      const root = container();
      const fromGroup = root?.contains(event.target) || group.containsCard(event.target);
      const intoGroup = (event.relatedTarget instanceof Node && root?.contains(event.relatedTarget))
        || group.containsCard(event.relatedTarget);
      if (fromGroup && !intoGroup) group.leave();
    },
  };
  return group;
}
