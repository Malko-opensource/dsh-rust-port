import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {desktopFeedContract,feedCoordinator,feedProvider,feedTarget} from './desktop-feed.mjs';
import {referenceBytes} from './reference-values.mjs';

test('desktop update feed transport replays the pinned packaged request contract',()=>{
  const read=path=>readFileSync(new URL('../'+path,import.meta.url),'utf8');
  const manifest=JSON.parse(read('upstream/translated.json'));
  const pinned=path=>referenceBytes(manifest.adapted.find(row=>row.path===path)).toString();
  const provider=pinned(feedProvider),coordinator=pinned(feedCoordinator);
  assert.equal(desktopFeedContract(provider,coordinator),read(feedTarget));
  const first=provider.match(/'(x-[^']+)': metadata.configVersion/)[1];
  assert.match(desktopFeedContract(provider.replace(first,'x-example-version'),coordinator),/\("x-example-version", snapshot\.config_version\)/);
  assert.throws(()=>desktopFeedContract(provider.replace("metadata.configVersion","metadata.version"),coordinator),/metadata property/);
  assert.throws(()=>desktopFeedContract(provider,coordinator.replace("gt(version, this.currentVersion())","true")),/request semantics/);
});
