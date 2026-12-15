// factoryKit (slot-bindings.js) for a host without an installed 'session' scope adapter: the same standard props,
// Factory renderer, locale seat and child renderers, without the SessionProvider the original kit adds for
// Session-scoped children (which needs that adapter). With an adapter installed it is factoryKit itself.
import {factoryKit, standardProps} from '../slot-bindings.js';
import {boundRenderFactorySlot, factoryChildKit} from '../slot-dispatch.js';

/**
 * Build one occurrence's kit.
 * @param host - Slot host face.
 * @param definition - the Factory definition.
 * @param rootBinding - the current root binding.
 * @param scopeBinding - the occurrence's Session binding (session-maybe Factories accept an absent binding).
 * @param occurrence - the occurrence identity.
 * @returns the kit, the registration kit, and the store actions.
 */
export function conversationKit(host, definition, rootBinding, scopeBinding, occurrence) {
  if (host.scope('session') !== undefined) return factoryKit(host, definition, rootBinding, scopeBinding, occurrence);
  const standard = standardProps(definition.scope, rootBinding, scopeBinding);
  const registrationKit = {renderFactorySlot:boundRenderFactorySlot(definition)};
  if (definition.locale !== undefined) {
    const bound = host.locale.bind(definition.locale);
    registrationKit.t = (key, params) => bound(key, params);
  }
  // 'conversation.content' declares no store (apply.ts:347-397); a stored Factory goes through factoryKit only.
  if (definition.store !== undefined) throw new Error(`factory '${definition.name}' declares a store; it needs a session scope adapter`);
  const childKit = factoryChildKit(host, definition, definition);
  if (childKit !== undefined) {
    registrationKit.renderSlot = childKit.renderSlot;
    if (childKit.renderSlotChain !== undefined) registrationKit.renderSlotChain = childKit.renderSlotChain;
  }
  return {kit:{...standard, ...registrationKit}, registrationKit, actions:undefined};
}
