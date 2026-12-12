import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import ts from 'typescript';
import {retiredSyntaxSource,retiredSyntaxTarget,retiredSyntaxContract} from './v4-retired-syntax.mjs';
import {retiredSyntaxCases} from './reference-v4-retired-syntax.mjs';
import {referenceBytes} from './reference-values.mjs';

const root=new URL('../',import.meta.url);
const manifest=JSON.parse(readFileSync(new URL('upstream/translated.json',root)));
const source=referenceBytes(manifest.adapted.find(r=>r.path===retiredSyntaxSource)).toString();
const emit=s=>retiredSyntaxContract(new Map([[retiredSyntaxSource,s]]));

test('retirement rules regenerate every pinned body and preserve eager String conversion',()=>{
  const target=emit(source);assert.equal(target,readFileSync(new URL(retiredSyntaxTarget,root),'utf8'));
  assert.ok(emit(source.replaceAll('must not contain a released tool-result wrapper','does not accept this block')).includes('does not accept this block'));
  assert.ok(emit(source.replaceAll("case 'team/message/queued':","case 'test/message-slot':")).includes('"test/message-slot"'));
  for(const [from,to] of [
    ["String(row['seq'])","String(row['time'])"],["row['ignorable'] !== true","!row['ignorable']"],
    ["if (Array.isArray(content)) content.forEach","content.forEach"],
    ["data['rawOutput']","data['summary']"],["=== 'block-end'","=== 'block-start'"],
    ["new SessionFormatUnsupportedMigrationError","new SessionFormatError"],
  ]){assert.ok(source.includes(from));assert.throws(()=>emit(source.replace(from,to)),/control flow or coercion sites/);}
});

test('original row owner preserves opaque values, dispatch order and the two Session exception identities',()=>{
  const {cases,labels,expected}=retiredSyntaxCases(manifest);
  assert.equal(cases.length,204);assert.equal(cases.filter(r=>r.stored).length,196);
  assert.deepEqual(new Set(expected.flatMap(r=>r.direct?[r.direct.name]:[])),new Set(['SessionFormatError','SessionFormatUnsupportedMigrationError','TypeError']));
  const direct=expected[labels.indexOf('developer role refusal precedes retired content')];
  assert.deepEqual(direct,{direct:{name:'SessionFormatError',message:'format v4 user/message at seq 2 content must not contain a released tool-result wrapper'},stored:'format v4 developer/message and developer role must occur together'});
  assert.equal(expected[labels.indexOf('original String(seq) output')].direct.message,'format v4 user/message at seq undefined content must not contain a released tool-result wrapper');
  assert.ok(expected.some(v=>v.direct?.message.includes('\ud800')));
  assert.ok(expected.filter((v,i)=>labels[i].startsWith('opaque nested replay ')&&v.direct===null).length>=7);
});

test('the installed original vocabulary recognizes current message slots and omits retired tags',()=>{
  const row=manifest.stringSets.find(r=>r.path==='packages/core/session/src/known-event-types.ts');
  const doc=ts.createSourceFile(row.path,referenceBytes(row).toString(),ts.ScriptTarget.Latest,true);
  const decl=doc.statements.flatMap(s=>s.declarationList?[...s.declarationList.declarations]:[])
    .find(d=>d.name.text==='KNOWN_SESSION_EVENT_TYPES');
  const original=decl.initializer.arguments[0].elements.map(e=>e.text);
  const rust=readFileSync(new URL(row.target,root),'utf8').split('];',1)[0];
  const installed=[...rust.matchAll(/&\[([0-9, ]+)\]/g)].map(m=>String.fromCharCode(...m[1].split(',').map(Number)));
  assert.deepEqual(installed,original);
  assert.equal(original.length,65);
  assert.ok(original.includes('developer/message')&&original.includes('team/message/queued'));
  assert.ok(!original.includes('tool/code-dispatch')&&!original.includes('tool/code-dispatch-start'));
});
