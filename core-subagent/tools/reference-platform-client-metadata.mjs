import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { runInNewContext } from 'node:vm';
import { root } from './convert.mjs';
import { units } from './language.mjs';
import { platformMetadataContract, platformMetadataSource, platformMetadataTarget } from './platform-client-metadata.mjs';
import { evaluateDeclarations } from './reference-declarations.mjs';
import { referenceBytes } from './reference-values.mjs';

export function comparePlatformClientMetadata(adapted, run) {
  const owner = adapted.find(row => row.path === platformMetadataSource);
  assert.equal(readFileSync(resolve(root, platformMetadataTarget), 'utf8'), platformMetadataContract(referenceBytes(owner)));
  const context = {};
  evaluateDeclarations(adapted, {
    [platformMetadataSource]: ['desktopClientHeaders', 'platformClientHeaders', 'platformWireLocale', 'mergePlatformCookies'],
  }, context);
  const original = runInNewContext(`({desktopClientHeaders, platformClientHeaders, platformWireLocale, mergePlatformCookies})`, context);
  const cases = [];
  const expected = [];
  for (const platform of [null, 'win32', 'darwin']) {
    for (const [locale, offset] of [['ZH-cn', 28800], ['zh_TW', 19800], ['en-US', -18000], ['zh ', 0], ['', 0]]) {
      const version = '0.2.3-alpha.3';
      cases.push({ kind: 'headers', platform, version, locale, offset });
      expected.push({
        desktop: Object.entries(original.desktopClientHeaders(platform)),
        headers: Object.entries(original.platformClientHeaders(platform, { version, locale, timezoneOffsetSeconds: offset })),
        locale: original.platformWireLocale(locale),
      });
    }
  }
  for (const [base, deployment] of [
    ['', ''], ['one=base;two=two', 'one=update;three=three'], ['a=x=y;A=case', 'a=last'],
    ['invalid; =empty;=skipped', 'x=\u0085value\u0085'], ['\ufeffa=first\u00a0', 'a=;b=\ud800'],
    ['repeat=first;repeat=last;z=v', 'repeat=deployment;repeat=ok'],
  ]) {
    cases.push({ kind: 'cookies', base: units(base), deployment: units(deployment) });
    expected.push(units(original.mergePlatformCookies(base, deployment)));
  }
  assert.deepEqual(run(cases), expected);
  return { cases: cases.length };
}
