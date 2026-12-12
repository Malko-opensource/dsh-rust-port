// The shared approval card of packages/client/ui-approval/src/client (ApprovalCard.tsx, ApprovalWarning.tsx) and the two
// registration lines of its apply(ctx) that cua also relies on: the `approval` dictionaries (index.ts:80) and the
// `conversation.approval.card` factory (index.ts:93-96). plugin.js (the port of index.ts) calls both; they stay exported
// so the card can be named without loading the whole ui-approval plugin.
import ApprovalCard from './ApprovalCard.svelte';
import { en, ja, es, fr, de, ru, pt, zh } from '../ported/packages/client/ui-approval/src/client/locales.ts';

export { ApprovalCard };
export const NS = 'approval';

/**
 * Register the shared approval card factory (original ui-approval index.ts:93-96).
 * @param ctx - client root context with `slots`.
 * @returns the registration's disposer.
 */
export function registerApprovalCard(ctx) {
  return ctx.slots.registerFactory({
    name: 'conversation.approval.card', scope: 'session', locale: NS,
    children: { 'conversation.approval.detail': { kind: 'single', scope: 'session' } },
  }, ApprovalCard);
}

/**
 * Register the `approval` dictionaries the card's locale seat reads (original ui-approval index.ts:80).
 * @param ctx - client root context with `effect` and `locale`.
 */
export function registerApprovalLocale(ctx) {
  return ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'ui-approval: dictionaries');
}
