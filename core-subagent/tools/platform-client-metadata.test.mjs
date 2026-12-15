import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { test } from 'node:test';
import { root } from './convert.mjs';
import { platformMetadataContract, platformMetadataSource, platformMetadataTarget } from './platform-client-metadata.mjs';

test('Platform headers and cookies regenerate from the pinned TypeScript AST', () => {
  const source = readFileSync(resolve(root, 'upstream/adapters', platformMetadataSource), 'utf8');
  const expected = readFileSync(resolve(root, platformMetadataTarget), 'utf8');
  assert.equal(platformMetadataContract(source), expected);
  assert.equal(platformMetadataContract(source.replaceAll('\n', '\r\n')), expected);
  assert.throws(() => platformMetadataContract(source.replace("header.split(';')", "header.split(',')")), /mergePlatformCookies/);
  assert.throws(() => platformMetadataContract(source.replace("'desktop-win'", "'windows'")), /desktopClientHeaders/);
  assert.throws(() => platformMetadataContract(source.replace("'zh_CN' : 'en_US'", "'en_US' : 'zh_CN'")), /platformWireLocale/);
});
