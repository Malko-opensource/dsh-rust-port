// Port of packages/client/ui-action-cards/src/client/mount.ts @ 841f76d (client entry of
// '@deepseek-ai/dsh-client-ui-action-cards'): provide the `actionCards` body registry and register the card frame in
// 'conversation.chat.turnTail', the hidden `action-card` block in 'conversation.chat.markdown.fence', the General
// settings switch and the copy. Same services, slots, ids, orders and effect labels as the original.
//
// Kinds register Svelte bodies: `ctx.actionCards.register({action, locale, Body})` inside their own `ctx.effect`
// (registry.js describes the body props).
import { ActionCardRegistry } from './registry.js';
import { ACTION_CARD_FENCE } from './cards.js';
import { HiddenCardBlock } from './HiddenCardBlock.js';
import ActionCardTail from './ActionCardTail.svelte';
import SettingsRow from './SettingsRow.svelte';
import { de, en, es, fr, ja, pt, ru, zh } from '../ported/packages/client/ui-action-cards/src/client/locales.ts';

export { ActionCardRegistry, ACTION_CARD_FENCE, HiddenCardBlock };

export const name = '@deepseek-ai/dsh-client-ui-action-cards';

/** Host entry whose `enabled` field the General settings row edits. */
const SETTINGS_NAMESPACE = 'action-cards';

/** Required services (cordis fiber inject). */
export const inject = ['slots', 'locale', 'remote', 'remote.actionCards', 'configForms'];

/**
 * Provide the body registry and register the UI for the plugin lifetime.
 * @param ctx - Client plugin context.
 */
export function apply(ctx) {
  // Built at the plugin's top level: kinds register into it from their own apply.
  const registry = new ActionCardRegistry(ctx);
  ctx.reflect.provide('actionCards', registry);
  ctx.effect(() => ctx.locale.register('actionCards', { en, zh, ja, es, fr, de, ru, pt }), 'action-cards: locale');
  ctx.slots.inject('conversation.chat.turnTail', () => ctx.slots.register({
    name: 'conversation.chat.turnTail', id: '@deepseek-ai/dsh-client-ui-action-cards', locale: 'actionCards',
    inject: sessionId => ({
      sessionId,
      hooks: { bodies: registry.source },
      bind: locale => ctx.locale.bind(locale),
      act: async (cardId, verb, payload) => {
        const result = await ctx.remote.actionCards.act(sessionId, cardId, verb, payload);
        return result.ok ? result.value : undefined;
      },
    }),
  }, ActionCardTail));
  ctx.slots.inject('conversation.chat.markdown.fence', () => ctx.slots.register(
    { name: 'conversation.chat.markdown.fence', key: ACTION_CARD_FENCE, id: '@deepseek-ai/dsh-client-ui-action-cards/block' }, HiddenCardBlock,
  ));
  const form = ctx.configForms.get(SETTINGS_NAMESPACE);
  ctx.effect(() => ctx.configForms.whileServed([SETTINGS_NAMESPACE], () => ctx.slots.inject('settings.general.group.display.item', () =>
    ctx.slots.register({
      name: 'settings.general.group.display.item', id: 'action-cards', order: 13, locale: 'actionCards',
      inject: () => ({ hooks: { cardSettings: form }, setEnabled: enabled => form.set('enabled', enabled) }),
    }, SettingsRow))), 'action-cards: settings row');
}
