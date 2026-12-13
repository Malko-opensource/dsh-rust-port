import assert from 'node:assert/strict';
import {test} from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {compile} from 'svelte/compiler';
import {trajectoryTimelineSource, trajectoryTimelineTarget, trajectoryTimelineControls} from './trajectory-timeline-source.mjs';

const root = new URL('../../../', import.meta.url);
const read = file => readFileSync(new URL(file, root), 'utf8');
const source = read('upstream/adapters/' + trajectoryTimelineSource);

test('the timeline event closures and viewport effects replay from the pinned TSX', () => {
  const digest = createHash('sha1').update('blob ' + Buffer.byteLength(source) + '\0').update(source).digest('hex');
  assert.equal(digest, 'fff4d75e022ddde35622b9377ce3b04274ae466d');
  assert.equal(trajectoryTimelineControls(source), read(trajectoryTimelineTarget));
  assert.throws(() => trajectoryTimelineControls(source.replace('const onWheel =', 'const changed =')), /wheel handler/);
  assert.throws(() => trajectoryTimelineControls(source.replace('const onPointerCancel =', 'const changed =')), /Missing TrajectoryTimeline binding/);
});
test('the ledger and timeline use the projected pointer controls in both render targets', () => {
  for (const generate of ['client', 'server']) {
    for (const component of ['TrajectoryTimeline', 'TrajectoryLedger']) {
      const filename = 'app/src/transcript-feedback/' + component + '.svelte';
      const result = compile(read(filename), {filename,generate});
      assert.deepEqual(result.warnings, []);
      assert.match(result.js.code, component === 'TrajectoryTimeline' ? /timelineGestures/ : /onRecordFocus/);
    }
  }
});
