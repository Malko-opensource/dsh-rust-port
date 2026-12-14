// Declarations of the browser Tool plugin entry (port of packages/client/ui-tool/src/client/index.ts): the runtime
// exports of plugin.js plus the original's type-only contract exports, so consumers (for example ui-skill's SkillRow,
// original SkillRow.tsx:5) type their toolview registrations against this entry rather than an internal path.
import type { Context as ClientContext } from "../ported/vendor/cordis/src/index.js";
import type {} from "../client-types/packages/client/ui-conversation/src/client/index.js";
import type {} from "../client-types/packages/client/ui-renderer/src/client/index.js";
import type {} from "../client-types/packages/client/ui-session/src/client/index.js";
export type {
  StartedToolCallViewProps, ToolCallCommonProps, ToolCallOwnerProps, ToolCallPhaseProps, ToolCallViewProps,
  ToolHostInfoInjected, ToolTreeProps, UserQuestionPanels, UserQuestionRecord,
} from "../client-modules/packages/client/ui-tool/src/client/contract/slots.js";
/** Package name of the client entry. */
export declare const name: "@deepseek-ai/dsh-client-ui-tool";
/** Required services: Slots, live Session paths, and the Remote face carrying the Host home used for POSIX `~`. */
export declare const inject: string[];
/**
 * Mount the whole-Tool renderers and built-in atomic Tool registrations.
 * @param ctx - Client root context.
 */
export declare function apply(ctx: ClientContext): void;
