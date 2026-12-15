import {test} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join} from 'node:path';
import {root} from './convert.mjs';
import {referenceBytes} from './reference-values.mjs';
import {displayProfilePath,displayTextPath,displayTextTarget,packageDisplayText as compile} from './package-display-text.mjs';

test('manifest text and ordered localized overrides are selected by the original package reader',()=>{
  const manifest=JSON.parse(fs.readFileSync(join(root,'upstream/translated.json')));
  const source=referenceBytes(manifest.adapted.find(r=>r.path===displayTextPath)).toString();
  const profile=referenceBytes(manifest.adapted.find(r=>r.path===displayProfilePath));
  const packageDisplayText=text=>compile(text,profile);
  assert.equal(packageDisplayText(source),fs.readFileSync(join(root,displayTextTarget),'utf8'));
  assert.match(packageDisplayText(source.replace('en: fallback ?? finalFallback','fr: fallback ?? finalFallback')),/result.insert\("fr"/);
  assert.throws(()=>packageDisplayText(source.replace('{ en: fallback ?? finalFallback, ...Object.fromEntries(entries) }',
    '{ ...Object.fromEntries(entries), en: fallback ?? finalFallback }')),/fallback key or spread order/);
  assert.throws(()=>packageDisplayText(source.replace('entries.length === 0','entries.length === 1')),/Unsupported package metadata/);
});
