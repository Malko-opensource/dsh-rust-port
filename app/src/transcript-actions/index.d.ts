import type {Component,Snippet} from "svelte";
import type {ChatViewSlotProps} from "../client-modules/packages/client/ui-chat/src/client/contract/slots.js";
type ViewContent=Snippet|string|number|bigint|boolean|undefined|null|Iterable<ViewContent>|PromiseLike<ViewContent>;
export interface MessageIconActionsProps {
  /** Plain text the copy action writes. */
  text: string
  /** Unix epoch ms for the clock label; omitted for transient messages. */
  time?: number | undefined
  /** Clock before icons (user) or after (assistant). */
  clock: 'start' | 'end'
  /** Fork the session at this message; omission hides the branch action. */
  onBranch?: (() => void) | undefined
  /** The message is not a completed transcript tail, so branch stays visible but unavailable. */
  branchUnavailable?: boolean | undefined
  /** Parent layout class composed onto the actions row. */
  className?: string | undefined
  /**
   * Slot-rendered actions owned by independent plugins, placed between the
   * built-in copy and branch controls.
   */
  extraActions?: ViewContent
  /**
   * Icon-row Turn-usage trigger (the TurnUsagePanel pill), seated after the
   * branch control at the end of the icon cluster.
   */
  usageAction?: ViewContent
  /** The owning view's locale seat, passed down as a plain prop. */
  t: ChatViewSlotProps['t']
}
export declare const MessageIconActions: Component<MessageIconActionsProps>;
