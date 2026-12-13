import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {webcrypto} from 'node:crypto';
import test from 'node:test';
import {runInNewContext} from 'node:vm';
import {rendererDiagnosticFiles,rendererDiagnosticSources} from './renderer-diagnostics.mjs';

const read = name => readFileSync(new URL('../' + name, import.meta.url), 'utf8');
test('primary diagnostic guards and messages regenerate from the pinned renderer, shell and preload', () => {
  const sources = new Map(rendererDiagnosticSources.map(path => [path, read('upstream/adapters/' + path)]));
  for (const [path, output] of rendererDiagnosticFiles(sources)) assert.equal(read(path), output);
  for (const [before, after] of [
    ["details.level !== 'error'", "details.level !== 'warning'"],
    ["code !== -3", "code !== -4"], ["details.reason !== 'clean-exit'", "details.reason !== 'crashed'"],
    ['event.senderFrame !== event.sender.mainFrame','event.senderFrame === undefined'],
    ['await startup\n','await Promise.resolve()\n'],
  ]) {
    const broken = new Map(sources);
    const [main] = rendererDiagnosticSources;
    broken.set(main, broken.get(main).replaceAll(before, after));
    assert.throws(() => rendererDiagnosticFiles(broken), /Unreviewed renderer diagnostic/);
  }
});
test('only the primary top-level application document receives the failure bridge', async () => {
  const script = read('desktop/src/renderer_boot.js');
  for (const [origin, frame, valid] of [['http://tauri.localhost', true, true], ['https://unrelated.test', true, false],
    ['http://tauri.localhost', false, false], ['https://tauri.localhost', true, false]]) {
    const calls = [];
    const window = {__TAURI_INTERNALS__: {invoke: (...args) => {calls.push(args); return Promise.resolve();}}};
    window.top = frame ? window : {};
    runInNewContext(script + '("proof", "http://tauri.localhost", () => {})', {window, location:{origin}, crypto:webcrypto});
    assert.equal(Boolean(window.dshDesktopBoot), valid);
    assert.equal(Boolean(window.__DSH_BOOT_READY__),valid);
    if (valid) {
      const gate=window.__DSH_BOOT_READY__;
      await window.dshDesktopBoot.ready();
      gate.resolve();
      await gate.promise;
      await window.dshDesktopBoot.failed('client mount failed');
      assert.match(window.__DSH_BOOT_DOCUMENT_ID__, /^[0-9a-f]{32}$/);
      assert.deepEqual(JSON.parse(JSON.stringify(calls)), [['shell_boot_ready',{token:'proof',documentId:window.__DSH_BOOT_DOCUMENT_ID__}],['shell_boot_failed', {token:'proof',documentId:window.__DSH_BOOT_DOCUMENT_ID__,message:'client mount failed',preload:false}]]);
    }
  }
});

test('preload exceptions use the renderer failure source and a reload gets a fresh document proof', () => {
  const script = read('desktop/src/renderer_boot.js');
  const payloads = [];
  for (let load = 0; load < 2; load++) {
    const window = {__TAURI_INTERNALS__: {invoke: (_cmd, payload) => {payloads.push(payload); return Promise.resolve();}}};
    window.top = window;
    runInNewContext(script + '("proof", "http://tauri.localhost", () => {throw new Error("preload unavailable")})',
      {window, location:{origin:'http://tauri.localhost'}, crypto:webcrypto});
  }
  assert.equal(payloads.length, 2);
  assert.equal(payloads[0].preload, true);
  assert.equal(payloads[0].message, 'preload unavailable');
  assert.notEqual(payloads[0].documentId, payloads[1].documentId);
});
