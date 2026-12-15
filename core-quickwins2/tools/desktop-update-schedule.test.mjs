import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {desktopUpdateSchedule,durationSource,scheduleSource,scheduleTarget} from './desktop-update-schedule.mjs';
import {referenceBytes} from './reference-values.mjs';

test('desktop update scheduling generates the original delays and rejects control flow changes',()=>{
  const read=path=>readFileSync(new URL('../'+path,import.meta.url),'utf8');
  const manifest=JSON.parse(read('upstream/translated.json'));
  const original=path=>referenceBytes(manifest.adapted.find(row=>row.path===path)).toString();
  const config=original(scheduleSource),duration=original(durationSource);
  assert.equal(desktopUpdateSchedule(config,duration),read(scheduleTarget));
  assert.match(desktopUpdateSchedule(config.replace('600_000','500_000'),duration),/DEFAULT_INTERVAL: u64 = 500000/);
  assert.throws(()=>desktopUpdateSchedule(config.replace('this.now() < this.nextCheck','this.now() > this.nextCheck'),duration),/check and disposal/);
  assert.match(desktopUpdateSchedule(config,duration.replace('value < 1_000','value < 2_000')),/MIN_DURATION: u64 = 2000/);
});
