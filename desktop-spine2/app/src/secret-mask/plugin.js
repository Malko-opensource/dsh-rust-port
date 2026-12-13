// Port of packages/client/ui-secret-mask/src/client/index.ts @ 841f76d (client entry of
// '@deepseek-ai/dsh-client-ui-secret-mask'); types erased.
/**
 * Credential display masking for sent Web user text: one UserText matcher and
 * its keyed `secret` node renderer. Masking changes only the drawn text; the
 * message text, copy actions, and model input keep the original characters.
 *
 * @module @deepseek-ai/dsh-client-ui-secret-mask/client
 */
import {SecretText} from './SecretText.js';
import {createSecretRule} from './secret-rule.js';
import {en, ja, es, fr, de, ru, pt, NS, zh} from '../client-modules/packages/client/ui-secret-mask/src/client/locales.js';

export {SecretText};
export const name = '@deepseek-ai/dsh-client-ui-secret-mask';

/** Required services: the copy, the node renderer registry, and the UserText rule registry. */
export const inject = ['locale', 'slots', 'uiConversation'];

/**
 * Register the dictionaries, the credential matcher, and its node renderer.
 * @param ctx - client root context.
 */
export function apply(ctx) {
  ctx.effect(() => ctx.locale.register(NS, {zh, en, ja, es, fr, de, ru, pt}), 'ui-secret-mask: dictionaries');
  ctx.uiConversation.userText.register(createSecretRule());
  ctx.slots.inject('conversation.user.text.node', () => ctx.slots.register({
    name:'conversation.user.text.node', key:'secret', priority:100, locale:NS,
  }, SecretText));
}
