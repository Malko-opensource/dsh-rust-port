import type {Component} from "svelte";
import type {} from "../client-modules/packages/client/ui-chat/src/client/conversation-nodes/request-prompt.js";
import type {ChatNodeViewProps,ChatViewSlotProps} from "../client-modules/packages/client/ui-chat/src/client/contract/slots.js";
import type {SystemMessageSections} from "../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js";
export interface SystemPromptRowProps {
  /** Complete model-visible prompt text. */
  text: string
  /** True when the prompt replaced an earlier one from this position in the history. */
  update?: boolean
  /** Section-attributed reading of an update; without it the body is the opaque text. */
  message?: SystemMessageSections | undefined
  /** The owning view's locale seat. */
  t: ChatViewSlotProps['t']
}
export declare const SystemPromptRow: Component<SystemPromptRowProps>;
export declare const SystemPromptNodeView: Component<Pick<ChatNodeViewProps<'system-prompt'>, 'node' | 't'>>;
