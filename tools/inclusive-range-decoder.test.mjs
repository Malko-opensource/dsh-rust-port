import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {inclusiveRangeDecoder} from './inclusive-range-decoder.mjs';
import {wireModuleId} from './wire-catalog.mjs';

const path='packages/session/session-format-v1-to-v2/src/codec.ts';
const manifest=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url)));
const source=referenceBytes(manifest.headerInputs.find(r=>r.path===path)).toString();
const owners=new Map([
  ['SessionFormatJsonValue',{kind:'Json'}],
  ['SessionFormatError',{kind:'Failure',rust:'crate::error_classes::'+wireModuleId('packages/session/session-format/src/error.ts')+'::SessionFormatError'}],
  ['sessionFormatCount',{kind:'count',rust:'crate::session_format_json::count'}],
]);
const lower=text=>inclusiveRangeDecoder(ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true),'decodeSeqRanges',
  (pkg,name)=>pkg==='@deepseek-ai/dsh-session-format'&&owners.get(name));

test('inclusive physical ranges bind their actual count validator, ordering and numeric operations',()=>{
  const actual=lower(source);
  assert.ok(actual);
  assert.ok(readFileSync(new URL('../runtime/src/session_header_contract.rs',import.meta.url),'utf8').includes(actual));
  assert.equal(lower(source.replaceAll('hasRange','sawPair').replaceAll('maxEntries','before')),actual);
  assert.match(lower(source.replace('sourceEventSeqs range start','left endpoint')),/left endpoint/);
  for(const [from,to] of [
    ['end >= maxEntries','end > maxEntries'],['end - start + 1','end - start'],
    ['entry[1]','entry[0]'],['current += 1','current += 2'],
    ['output.push(current)','output.push(start)'],['seen.has(source)','seen.delete(source)'],
    ['source <= (output[index - 1]','source < (output[index - 1]'],
    ['const seen = new Set<number>()','const seen = new Set<string>()'],
    [`sessionFormatCount(entry, 'sourceEventSeqs member')`,`sessionFormatSafeInteger(entry, 'sourceEventSeqs member')`],
    ['readonly number[] {\n  if (!Array.isArray(value))','number[] {\n  if (!Array.isArray(value))'],
    ['@deepseek-ai/dsh-session-format\'','./impostor.ts\''],
  ]){assert.ok(source.includes(from),from);assert.equal(lower(source.replaceAll(from,to)),undefined,to);}
  assert.equal(lower(source+'\nconst Array = globalThis.Array;'),undefined);
});
