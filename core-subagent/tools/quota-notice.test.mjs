import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { quotaHostSource, quotaHostTarget, quotaNoticeEvent, quotaNoticeHost, quotaNoticeSource, quotaNoticeTarget } from './quota-notice.mjs';
import { accountNoticeSource, settingsPlugin, settingsPluginPath, settingsPluginTarget } from './settings-plugin.mjs';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const original = path => read('upstream/adapters/' + path);

test('the live filter, shell warning and mounted account notices survive regeneration', () => {
  const chat = original(quotaNoticeSource);
  const host = original(quotaHostSource);
  const accounts = original(accountNoticeSource);
  const settings = original(settingsPluginPath);
  assert.equal(quotaNoticeEvent(chat), read(quotaNoticeTarget));
  assert.equal(quotaNoticeHost(host), read(quotaHostTarget));
  const shell = settingsPlugin(settings, accounts);
  assert.equal(shell.code, read(settingsPluginTarget));
  assert.match(shell.code, /export function apply\(ctx\) \{\s+installAccountNotices\(ctx\);/);
  assert.throws(() => quotaNoticeEvent(chat.replace('quotaNoticeHolds.size > 0', 'quotaNoticeHolds.size > 1')), /publication changed/);
  assert.throws(() => quotaNoticeHost(host.replace('String(notice.seq)', 'String(notice.code)')), /host changed/);
  assert.throws(() => settingsPlugin(settings, accounts.replaceAll("'shell.quota-notice'", "'shell.unrelated'")), /notice slots changed/);
});
