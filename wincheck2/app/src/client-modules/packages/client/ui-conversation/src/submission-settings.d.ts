import z from "../../../../../gateway/declarations/vendor/schemastery/src/index.js";
export declare const CONVERSATION_SETTINGS_NAMESPACE = "ui-conversation";
export declare const BUSY_ENTER_FIELD = "busyEnter";
export declare const BUSY_ENTER_BEHAVIORS: readonly ["queue", "steer"];
export type BusyEnterBehavior = typeof BUSY_ENTER_BEHAVIORS[number];
export declare const DEFAULT_BUSY_ENTER_BEHAVIOR: BusyEnterBehavior;
export interface ConversationSettings {
    busyEnter: BusyEnterBehavior;
}
export declare const ConversationSettingsFields: {
    busyEnter: z<"queue" | "steer", "queue" | "steer", "defined">;
};
export declare const ConversationSettingsSchema: z<Schemastery.ObjectS<NoInfer<{
    busyEnter: z<"queue" | "steer", "queue" | "steer", "defined">;
}>>, Schemastery.ObjectT<NoInfer<{
    busyEnter: z<"queue" | "steer", "queue" | "steer", "defined">;
}>>, "plain">;
