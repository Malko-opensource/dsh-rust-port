import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';
import { expect, it, vi } from 'vitest';
import RootOutlet from '../../app/src/RootOutlet.svelte';
import Transcript from '../../app/src/SessionTranscript.svelte';
import { createQuotaNotice, registerQuotaNotice } from '../../app/src/transcript-feedback/quota-notice.js';
import { Context } from '../../app/src/ported/vendor/cordis/src/index.js';
import { SlotRegistry } from '../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import { installProductLocale } from '../../app/src/product-locale.js';
import { en } from '../../app/src/ported/packages/client/ui-chat/src/client/locale.ts';
import { mountComponent } from './mount.svelte.js';
import QuotaShellProbe from './QuotaShellProbe.svelte';

const quotaFailure = (seq, code) => ({ event: {
  seq, time: seq * 1000, type: 'turn/end', data: {
    turn: seq, reason: { kind: 'error', error: { code, message: code } },
  },
} });

it('opens the shell warning from a live transcript append and ignores old history', async () => {
  const old = quotaFailure(1, 'ACCOUNT_QUOTA');
  const live = quotaFailure(2, 'QUOTA');
  let releaseLive;
  mockIPC((command, args) => {
    if (command === 'open_session_history') return 28;
    if (command === 'close_session_history') return;
    if (command === 'session_turn_outline') return '[]';
    if (command === 'session_history_page') return JSON.stringify({ records: [old], cursor: 1, hasMore: false });
    if (command === 'session_output_next') {
      if (args.afterRevision !== null) return 'null';
      return new Promise(resolve => { releaseLive = () => resolve(JSON.stringify({ durableCursor: 2, revision: 1 })); });
    }
    if (command === 'session_history_tail') {
      expect(args).toEqual({ lease: 28, after: 1, through: 2 });
      return JSON.stringify({ records: [live], cursor: 2, outline: [], queue: [] });
    }
    throw Error(command);
  });
  const ctx = new Context();
  const slots = new SlotRegistry(ctx);
  const quota = createQuotaNotice();
  ctx.provide('chatQuotaNotice', quota);
  slots.installLocale(installProductLocale(ctx, { languages: ['en'] }));
  slots.register({ name: 'root', children: { 'shell.overlay': { kind: 'list', scope: 'root' } } }, QuotaShellProbe);
  registerQuotaNotice(ctx, quota);
  const shellTarget = document.body.appendChild(document.createElement('div'));
  const transcriptTarget = document.body.appendChild(document.createElement('div'));
  let shell, transcript;
  try {
    shell = mountComponent(RootOutlet, shellTarget, { registry: slots.hostFace(), owner: {} });
    transcript = mountComponent(Transcript, transcriptTarget, {
      workspaceId: 'work', sessionId: 'session', language: 'en', title: 'Session',
      onClose() {}, base: { close: 'Close', retry: 'Retry' }, commandContext: ctx,
    });
    await vi.waitFor(() => expect(releaseLive).toBeTypeOf('function'));
    expect(quota.hooks.notice.getSnapshot()).toBeNull();
    const warning = () => [...document.querySelectorAll('[role="alert"]')].find(el => el.textContent.includes(en['message.failure.quota']));
    expect(warning()).toBeUndefined();
    releaseLive();
    await vi.waitFor(() => expect(warning()).toBeTruthy());
    expect(quota.hooks.notice.getSnapshot()).toEqual({ code: 'QUOTA', seq: 1 });

    const releaseEarlier = quota.keepNoticeOpen();
    quota.publishAppend([old]);
    expect(quota.hooks.notice.getSnapshot()).toEqual({ code: 'QUOTA', seq: 1 });
    quota.dismissNotice();
    quota.publishAppend([old]);
    const releaseCurrent = quota.keepNoticeOpen();
    releaseEarlier();
    quota.publishAppend([live]);
    expect(quota.hooks.notice.getSnapshot()).toEqual({ code: 'ACCOUNT_QUOTA', seq: 2 });
    releaseCurrent();
    quota.publishAppend([live]);
    expect(quota.hooks.notice.getSnapshot()).toEqual({ code: 'QUOTA', seq: 3 });
    quota.dismissNotice();
    await vi.waitFor(() => expect(warning()).toBeUndefined());
  } finally {
    await transcript?.destroy();
    await shell?.destroy();
    await ctx.fiber.dispose();
    shellTarget.remove();
    transcriptTarget.remove();
    clearMocks();
  }
});
