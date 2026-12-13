import type {Component} from "svelte";
import type {TranslateNS} from "../ported/packages/client/ui-slots/src/client/locale-types.js";
import type {NS} from "../client-modules/packages/client/ui-trajectory/src/client/locales.js";
export interface TrajectoryToolbarProps {
  /** Whether timeline blocks use recorded durations instead of equal widths. */
  actualDuration: boolean
  /** Select recorded-duration or equal-width blocks. */
  onActualDurationChange: (actualDuration: boolean) => void
  /** Whether recorded timing retains idle gaps between operations. */
  actualTime: boolean
  /** Select complete wall-clock timing or idle-compressed timing. */
  onActualTimeChange: (actualTime: boolean) => void
  /** Whether every collapsible turn is currently folded. */
  allTurnsCollapsed: boolean
  /** Fold or expand every collapsible turn. */
  onToggleAllTurns: () => void
  /** Whether every collapsible assistant's tool calls are currently folded. */
  allAssistantsCollapsed: boolean
  /** Fold or expand tool calls under every collapsible assistant. */
  onToggleAllAssistants: () => void
  /** Whether every tool's nested calls are currently folded. */
  allSubCallsCollapsed: boolean
  /** Fold or expand nested calls under every tool. */
  onToggleAllSubCalls: () => void
  /** Current live ledger search query. */
  searchQuery: string
  /** Update the live ledger search query. */
  onSearchQueryChange: (query: string) => void
  /** Translate a toolbar dictionary key. */
  t: TranslateNS<typeof NS>
}
export declare const TrajectoryToolbar: Component<TrajectoryToolbarProps>;
