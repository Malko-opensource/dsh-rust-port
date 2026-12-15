import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {
  desktopBrandFontLicense, desktopInjectionClientFiles, desktopInjectionSources,
  desktopWebEntry, desktopWebEntrySource, desktopWebViteSource,
} from './desktop-web-entry.mjs';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const input = path => read('upstream/adapters/' + path);

test('primary entry, declarations and font license regenerate from staged original sources', () => {
  assert.equal(desktopWebEntry(input(desktopWebEntrySource)), read('app/src/boot.js'));
  assert.equal(desktopBrandFontLicense(input(desktopWebViteSource)), read('app/brand-font-license.mjs'));
  const sources = new Map(desktopInjectionSources.map(path => [path, input(path)]));
  for (const [target, bytes] of desktopInjectionClientFiles(sources)) assert.equal(bytes, read(target));
});

test('an upstream change to transport ownership, script order or failure cannot be silently dropped', () => {
  const source = input(desktopWebEntrySource);
  for (const [from, to] of [
    ['ownsHost: true, streamBaseUrl', 'ownsHost: false, streamBaseUrl'],
    ['script.src = src', 'script.async = true\n        script.src = src'],
    ['gate.reject(error)', 'gate.resolve()'],
  ]) {
    assert.ok(source.includes(from));
    assert.throws(() => desktopWebEntry(source.replace(from, to)), /Unreviewed desktop injection protocol/);
  }
});
