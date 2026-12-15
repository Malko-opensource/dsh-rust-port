// Port of packages/client/ui-session/src/client/session-provider.tsx @ 841f76d.
/** Session-owned rendering semantics for the standard SessionProvider seat. */

/**
 * Render the selected Session body or its empty branch.
 * @param binding - current Session scope binding.
 * @param props - standard Session area render props ({empty?, children}).
 * @returns the selected Session subtree as native slot content.
 */
export function renderSessionArea(binding, { empty, children }) {
  if (binding.key === undefined) return empty?.() ?? null;
  return children;
}
