import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {desktopConfigurationPrompt,configurationMain,configurationCopy,configurationTarget} from './desktop-configuration-prompt.mjs';
import {referenceBytes} from './reference-values.mjs';

test('update configuration recovery replays the pinned buttons, actions, and messages',()=>{
  const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
  const manifest=JSON.parse(read('upstream/translated.json'));
  const pinned=path=>referenceBytes(manifest.adapted.find(r=>r.path===path)).toString();
  const main=pinned(configurationMain),copy=pinned(configurationCopy);
  assert.equal(desktopConfigurationPrompt(main,copy),read(configurationTarget));
  assert.throws(()=>desktopConfigurationPrompt(main.replace('index: 1, run: () => { shell.showItemInFolder(channelSettings.path)', 'index: 0, run: () => { shell.showItemInFolder(channelSettings.path)'),copy),/button behavior/);
  assert.match(desktopConfigurationPrompt(main,copy.replace("cleanup: 'updateConfigurationCleanup'","cleanup: 'updateConfigurationFormat'")),/"cleanup" => m.updateConfigurationFormat/);
});
