import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import ts from 'typescript';
import {recordKeyGuards} from './record-key-guards.mjs';
import {referenceBytes} from './reference-values.mjs';
import {releaseRoot,formatRoot} from './session-header-catalog.mjs';
import {wireModuleId} from './wire-catalog.mjs';

const path=releaseRoot(0)+'validation-helpers.ts';
const manifest=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url)));
const source=referenceBytes(manifest.headerInputs.find(row=>row.path===path)).toString();
const pkg='@deepseek-ai/dsh-session-format';
const owners=new Map([
  ['SessionFormatError',{kind:'error',rust:'crate::error_classes::'+wireModuleId(formatRoot+'error.ts')+'::SessionFormatError'}],
  ['isSessionFormatJsonObject',{kind:'predicate',rust:'crate::session_format_json::is_object'}],
  ['SessionFormatJsonValue',{kind:'type'}],
]);
function lower(text){
  const file=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true);
  return recordKeyGuards(file,(module,name)=>module===pkg&&owners.get(name));
}

test('released record helpers preserve imported owners, required keys and source check order',()=>{
  const rows=lower(source);
  assert.deepEqual(rows.map(r=>[r.name,r.kind]),[['releasedV0Record','record'],['assertReleasedV0Keys','keys']]);
  const output=readFileSync(new URL('../runtime/src/session_header_contract.rs',import.meta.url),'utf8');
  for(const r of rows) assert.ok(output.includes(r.code));
  const swap=source.replace(/(  const unexpected[^\n]*\n  if \(unexpected[^\n]*\n)(  const missing[^\n]*\n  if \(missing[^\n]*\n)/,'$2$1');
  assert.notEqual(swap,source);
  const order=text=>{const code=lower(text)[1].code;return code.indexOf('record.0.keys()')<code.indexOf('record.0.field(key)');};
  assert.equal(order(source),true);assert.equal(order(swap),false);
  const renamed=source.replaceAll('releasedV0Record','admitRecord').replaceAll('unexpected','surplus');
  assert.equal(lower(renamed)[0].rust,'f_admitRecord');
  assert.notEqual(lower(renamed)[1].code,rows[1].code);
  for(const [a,b] of [
    [pkg,'./different-owner.ts'],['new Set([...required, ...optional])','new Set([...optional])'],
    ['!allowed.has(key)','allowed.has(key)'],['Object.hasOwn(record, key)','key in record'],
    ['JSON.stringify(missing)','String(missing)'],['unexpected !== undefined','unexpected'],
    ['required: readonly string[]','required: readonly number[]'],
    ['record: Readonly<Record<string, unknown>>','record: Record<string, unknown>'],
    ['return value as Record<string, SessionFormatJsonValue>','return {} as Record<string, SessionFormatJsonValue>'],
    ['label: string,\n): void','Set: string,\n): void'],
    ['  const unexpected','  doSomething();\n  const unexpected'],
  ]){assert.ok(source.includes(a),a);assert.equal(lower(source.replaceAll(a,b)),undefined,b);}
  assert.equal(lower(source+'\ninstall()'),undefined);
});
