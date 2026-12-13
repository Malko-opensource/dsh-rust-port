// Svelte stand-in for the Tool view host's useDisclosure hook prop (React side: useState in the test).
export function useDisclosure() {
  let expanded = $state(false);
  return { get expanded() { return expanded; }, toggle() { expanded = !expanded; } };
}
