import AccountNotices from './AccountNotices.svelte';
import AccountNoticeStack from './AccountNoticeStack.svelte';
import AccountQuotaNotice from './AccountQuotaNotice.svelte';
import AccountSessionExpired from './AccountSessionExpired.svelte';
import { hasNativeAccountTransport, observeNativeAccount } from './native-account.js';
import * as notificationLocale from '../ported/packages/client/ui-account-notifications/src/client/locales.ts';
import { en, zh, ja, es, fr, de, ru, pt } from '../ported/packages/client/ui-settings-account/src/client/locales.ts';

const locale = 'settings.account.notices';

/** Install the notice consumers from the real settings plugin. */
export function installAccountNotices(ctx) {
  ctx.effect(() => ctx.locale.register(locale, { en, zh, ja, es, fr, de, ru, pt }), 'account notice labels');

  if (ctx.connection.interactions === 'answer') {
    ctx.slots.inject('shell.overlay', () => ctx.slots.register({
      name: 'shell.overlay',
      id: 'account.session-expired',
      locale,
      inject: () => ({
        subscribeSessionExpired: listener => ctx.remote.$on('deepseek-account/session-expired', listener),
      }),
    }, AccountSessionExpired));
  }

  if (ctx.connection.interactions === 'answer' && hasNativeAccountTransport()) {
    registerAccountNotices(ctx, { account: observeNativeAccount(ctx) });
    return;
  }

  ctx.inject(['accountUi'], scope => {
    const owner = scope.accountUi;
    const account = {
      getSnapshot: () => owner.getSnapshot(),
      subscribe: listener => scope.on('account-ui/change', () => listener()),
    };
    registerAccountNotices(scope, { account });
  });
}

/**
 * Attach the settings row and quota claimant to their slots.
 * account, notices, and platformPage are public HostObservables from their owners.
 */
export function registerAccountNotices(ctx, {
  account, notices, platformPage, platformAvailable = false,
}) {
  ctx.slots.inject('settings.notice', () => ctx.slots.register({
    name: 'settings.notice',
    inject: () => ({ hooks: { account } }),
    children: { 'settings.launcher.notifications': { kind: 'single', scope: 'root' } },
  }, AccountNotices));

  if (notices !== undefined) {
    ctx.effect(() => ctx.locale.register('account.notifications', notificationLocale), 'account notice dictionaries');
    ctx.slots.inject('settings.launcher.notifications', () => ctx.slots.register({
      name: 'settings.launcher.notifications',
      locale: 'account.notifications',
      inject: () => ({ hooks: { notices } }),
    }, AccountNoticeStack));
  }

  ctx.slots.inject('shell.quota-notice', () => ctx.slots.register({
    name: 'shell.quota-notice',
    locale,
    select: owner => owner.code === 'ACCOUNT_QUOTA' ? owner : null,
    inject: () => ({
      hooks: { account, ...(platformPage === undefined ? {} : { platformPage }) },
      platformAvailable: platformAvailable && platformPage !== undefined,
    }),
  }, AccountQuotaNotice));
}
