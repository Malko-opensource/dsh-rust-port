export interface InspectButtonProps {
  /** Localized action label. */
  label: string
  /** Open the owning row's inspector record. */
  onClick: () => void
  /** Placement class from the owning row. */
  className?: string | undefined
}
declare const component: import("svelte").Component<InspectButtonProps>;
export default component;
