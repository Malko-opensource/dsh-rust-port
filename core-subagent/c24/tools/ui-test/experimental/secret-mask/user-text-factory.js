// Former test stand-in for the `conversation.user.text` Factory (packages/client/ui-conversation/src/client/apply.ts:
// 163-187 @ 841f76d). The product's ui-conversation plugin (app/src/composer/plugin.js) now registers that Factory, its
// base rules and its 'text' / 'session' node renderers itself, so this module registers nothing; it stays as the
// benches' install hook.
export const name='w3-test-user-text';
export const inject=['slots','uiConversation'];
export function apply() {}
