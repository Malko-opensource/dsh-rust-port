import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {desktopDevtoolsContract,desktopDevtoolsSource,desktopDevtoolsTarget} from './desktop-devtools.mjs';
import {referenceBytes} from './reference-values.mjs';

test('desktop DevTools keeps both pinned activation checks and the exact opt-out',()=>{
  const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
  const manifest=JSON.parse(read('upstream/translated.json'));
  const source=referenceBytes(manifest.adapted.find(r=>r.path===desktopDevtoolsSource)).toString();
  assert.equal(desktopDevtoolsContract(source),read(desktopDevtoolsTarget));
  assert.match(desktopDevtoolsContract(source.replaceAll("DSH_DESKTOP_OPEN_DEVTOOLS !== '0'","DSH_DESKTOP_OPEN_DEVTOOLS !== 'off'")),/OsStr::new\("off"\)/);
  assert.throws(()=>desktopDevtoolsContract(source.replace('activate && development','development')),/guard/);
});
