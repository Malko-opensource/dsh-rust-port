import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {numericCaptureCodec} from './numeric-capture-codecs.mjs';
import {rawFilenamePath} from './session-artifacts.mjs';

const source=readFileSync(new URL('../upstream/adapters/'+rawFilenamePath,import.meta.url),'utf8');
const resolve=(specifier,name)=>specifier==='./json.ts'&&name==='sessionFormatVersion'?'crate::session_format_json::numeric_version':undefined;
const lower=text=>numericCaptureCodec(rawFilenamePath,text,resolve);
test('canonical raw log functions use their imported validator and exact private optional capture',()=>{
  const rows=lower(source);
  assert.deepEqual(rows.map(r=>[r.name,r.kind]),[['sessionFormatLogFilename','format'],['parseSessionFormatLogFilename','parse']]);
  const output=readFileSync(new URL('../runtime/src/session_artifacts.rs',import.meta.url),'utf8');
  for(const row of rows)assert.ok(output.includes(row.code));
  assert.match(rows[1].code,/\.capture\(text, 1\)\?/);
  const renamed=source.replaceAll('CANONICAL_LOG_FILENAME','LOG').replaceAll('session.jsonl','record.jsonl')
    .replaceAll('match[1]', 'match[2]').replace('parseSessionFormatLogFilename','readRecord').replace('if (match[2] === undefined) return 0','if (match[2] === undefined) return 42');
  const alternative=lower(renamed);assert.equal(alternative[1].name,'readRecord');assert.match(alternative[1].code,/capture\(text, 2\)/);
  assert.match(alternative[1].code,/Some\(42\.0\)/);assert.notEqual(alternative[0].code,rows[0].code);
  for(const change of [
    source.replace('/u\n','/gu\n'),source.replace("'./json.ts'","'./other.ts'"),
    source.replace('Number(match[1])','parseInt(match[1])'),source.replace('Number.isSafeInteger','Number.isInteger'),
    source.replace('if (match === null) return undefined','if (match === null) return 0'),
    source.replace('const version = Number(match[1])','const version = Number(match[0])'),
    source.replace('return generation === 0','return version === 0'),source+'\nexternalEffect()',
  ])assert.equal(lower(change),undefined);
});
