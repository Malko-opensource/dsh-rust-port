import z from "../../../../../ported/vendor/schemastery/src/index.js";
export const CONVERSATION_SETTINGS_NAMESPACE = 'ui-conversation';
export const BUSY_ENTER_FIELD = 'busyEnter';
export const BUSY_ENTER_BEHAVIORS = ['queue', 'steer'];
export const DEFAULT_BUSY_ENTER_BEHAVIOR = 'queue';
export const ConversationSettingsFields = {
    [BUSY_ENTER_FIELD]: z.union([...BUSY_ENTER_BEHAVIORS]).default(DEFAULT_BUSY_ENTER_BEHAVIOR),
};
export const ConversationSettingsSchema = z.object(ConversationSettingsFields);
