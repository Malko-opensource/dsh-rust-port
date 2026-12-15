import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {desktopMainFailureContract,desktopMainFailureSource,desktopMainFailureTarget} from './desktop-main-failure.mjs';
import {referenceBytes} from './reference-values.mjs';

test('desktop startup failure replays optional file output before recovery and the fallback exit',()=>{
  const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
  const manifest=JSON.parse(read('upstream/translated.json'));
  const source=referenceBytes(manifest.adapted.find(r=>r.path===desktopMainFailureSource)).toString();
  assert.equal(desktopMainFailureContract(source),read(desktopMainFailureTarget));
  assert.match(desktopMainFailureContract(source.replace(/app\.exit\(1\)\s*\n\}\)\s*$/, 'app.exit(2)\n})\n')),/EXIT_CODE: i32 = 2/);
  assert.throws(()=>desktopMainFailureContract(source.replace('await writeFile(diagnosticFile','void writeFile(diagnosticFile')),/diagnostic flow/);
});
