import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {desktopProtocolContract,desktopProtocolSource,desktopProtocolTarget} from './desktop-protocol.mjs';
import {referenceBytes} from './reference-values.mjs';

test('desktop protocol replays registration, exact URI matching, and focus from the original source',()=>{
  const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
  const manifest=JSON.parse(read('upstream/translated.json'));
  const source=referenceBytes(manifest.adapted.find(r=>r.path===desktopProtocolSource)).toString();
  assert.equal(desktopProtocolContract(source),read(desktopProtocolTarget));
  assert.match(desktopProtocolContract(source.replace("'dsh://open/'","'dsh://launch/'")),/dsh:\/\/launch\//);
  assert.throws(()=>desktopProtocolContract(source.replace('=== \'dsh://open\'','!== \'dsh://open\'')),/Unmapped desktop protocol URL/);
});
