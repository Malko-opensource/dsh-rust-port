import { createSnapshotStore } from '../ported/packages/client/store/src/index.ts';
import { de, en, es, fr, ja, pt, ru, zh } from '../ported/packages/client/ui-chat/src/client/locale.ts';
import { quotaEventCode } from './quota-event.js';
import QuotaNoticeHost from './QuotaNoticeHost.svelte';

const locale = 'chat.quota-notice';
const dictionaries = { de, en, es, fr, ja, pt, ru, zh };

export function createQuotaNotice() {
  const notice = createSnapshotStore(null);
  const holds = new Set();
  let seq = 0;
  return {
    hooks: { notice },
    publishAppend(records) {
      for (const { event } of records) {
        const code = quotaEventCode(event);
        if (!holds.size && code !== undefined) notice.set({ code, seq: ++seq });
      }
    },
    dismissNotice() {
      holds.clear();
      notice.set(null);
    },
    keepNoticeOpen() {
      if (notice.getSnapshot() === null) return () => {};
      const token = Symbol();
      holds.add(token);
      return () => { holds.delete(token); };
    },
  };
}

export function registerQuotaNotice(ctx, owner) {
  ctx.effect(() => ctx.locale.register(locale, dictionaries), 'chat: quota strings');
  ctx.slots.inject('shell.overlay', () => ctx.slots.register({
    name: 'shell.overlay', id: 'chat.quota-notice', locale,
    children: { 'shell.quota-notice': { kind: 'chain', scope: 'root' } },
    inject: () => ({ hooks: owner.hooks, dismissNotice: owner.dismissNotice, keepNoticeOpen: owner.keepNoticeOpen }),
  }, QuotaNoticeHost));
}
