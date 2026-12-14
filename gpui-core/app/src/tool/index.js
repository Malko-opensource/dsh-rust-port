// Port of packages/client/ui-tool/src/client/index.ts: the browser Tool plugin — whole-call composition and keyed
// atomic Tool views. Type-only exports of the original (StartedToolCallViewProps, ToolCallCommonProps,
// ToolCallOwnerProps, ToolCallPhaseProps, ToolCallViewProps, ToolHostInfoInjected, ToolTreeProps, UserQuestionPanels,
// UserQuestionRecord) have no runtime value.
export {name, apply, inject} from './plugin.js';
