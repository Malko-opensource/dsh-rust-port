import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {historicalInputContract,historicalInputSource,historicalInputTarget} from './historical-generation-input.mjs';
import {historicalInputCases} from './reference-historical-input.mjs';
import {referenceBytes} from './reference-values.mjs';

const root=new URL('../',import.meta.url);
const manifest=JSON.parse(readFileSync(new URL('upstream/translated.json',root)));
const source=referenceBytes(manifest.adapted.find(r=>r.path===historicalInputSource)).toString();
test('pinned migration parser contract and observable recovery points are replayable',async()=>{
  assert.equal(historicalInputContract(source),readFileSync(new URL(historicalInputTarget,root),'utf8'));
  for(const [before,after] of [
    ['this.rowIndex += 1','this.rowIndex += 2'],[".type === 'turn/end'",".type === 'turn/start'"],
    ['this.issue ??= asError(error)','this.issue = asError(error)'],
    ['this.fragments.length > 0','this.fragments.length > 1'],['this.restore.decodeRow(row)','this.restore.decodeRow(null)'],
  ]){assert.ok(source.includes(before),before);assert.throws(()=>historicalInputContract(source.replace(before,after)),/Unreviewed/);}
  const {labels,expected}=await historicalInputCases(manifest);
  const result=label=>expected[labels.indexOf(label)];
  assert.deepEqual(result('UTF-8 code point and record split across frames'),{data:[{text:'가😀'}]});
  assert.deepEqual(result('earliest syntax error, then duplicate discriminator'),{error:'corrupt session log: row 2 is not valid JSON'});
  assert.deepEqual(result('refuse an unfinished record in complete frames before torn suffix'),{error:'corrupt Zstandard session log: complete frame contains a torn JSONL record'});
  assert.deepEqual(result('work chunk splits a UTF-8 scalar'),{data:[{text:'가😀'}]});
  assert.deepEqual(result('replacement decoding of invalid UTF-8'),{data:[{text:'가�'}]});
  assert.equal(expected.length,38);
});
