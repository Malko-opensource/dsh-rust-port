import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {desktopBrowserContract} from './desktop-browser.mjs';

const path = 'apps/desktop/src/browser-guests.ts';
const original = new Map(['browser-guests.ts', 'ipc.ts'].map(file => {
  const key = 'apps/desktop/src/' + file;
  return [key, readFileSync(new URL('../upstream/adapters/' + key, import.meta.url), 'utf8')];
}));
const lines = original.get(path).split('\n');
const capture = lines.find(line => line.includes('browserSession.setDisplayMediaRequestHandler'));
const download = lines.find(line => line.includes("browserSession.on('will-download'"));
const convert = change => {
  const input = change(original.get(path));
  assert.notEqual(input, original.get(path));
  return desktopBrowserContract(new Map(original).set(path, input)).rust;
};

test('guest request generation follows the bound callbacks and their registration order', () => {
  const contract = desktopBrowserContract(original).rust;
  assert.match(contract, /GUEST_REQUESTS[^\n]+GuestRequest::Permission, GuestRequest::ScreenCapture, GuestRequest::Download/);
  assert.equal(convert(source => source.replace(capture, capture.replaceAll('callback', 'reply'))), contract);
  assert.match(convert(source => source.replace(capture + '\n' + download, download + '\n' + capture)),
    /GUEST_REQUESTS[^\n]+GuestRequest::Permission, GuestRequest::Download, GuestRequest::ScreenCapture/);
});

test('guest request generation rejects grants, missing handlers and callbacks with other effects', () => {
  for (const edit of [
    line => '', line => line + '\n' + line,
    line => line.replace('callback({})', 'callback({video: source})'),
    line => line.replace('callback({})', 'approve({})'),
    line => line.replace('callback({})', 'if (allowed) callback({})'),
    line => line.replace('callback({})', 'callback({}); notify()'),
    line => line.replace('((_request,', '(async (_request,'),
    line => line.replace('setDisplayMediaRequestHandler(', 'setDisplayMediaRequestHandler?.('),
    line => line.replace('browserSession.', 'other.'),
  ]) assert.throws(() => convert(source => source.replace(capture, edit(capture))), /policy predicate/);
  assert.throws(() => convert(source => source.replace('callback(false)', 'callback(true)')), /policy predicate/);
  assert.throws(() => convert(source => source.replace(download, download.replace('event.preventDefault()', 'other.preventDefault()'))), /policy predicate/);
});
