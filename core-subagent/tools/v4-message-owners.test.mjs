import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import ts from 'typescript';
import {messageOwnerSources,messageOwnerContract,messageOwnerTarget} from './v4-message-owners.mjs';
import {messageOwnerCases} from './reference-v4-message-owners.mjs';
import {referenceBytes} from './reference-values.mjs';
const root=new URL('../',import.meta.url),manifest=JSON.parse(readFileSync(new URL('upstream/translated.json',root)));
const reference=p=>referenceBytes(manifest.adapted.find(r=>r.path===p)).toString();
const inputs=new Map(messageOwnerSources.map(p=>[p,reference(p)]));
test('V4 message-owner slots, diagnostics and dispatch regenerate from pinned ASTs',()=>{
  const rust=messageOwnerContract(inputs);assert.equal(rust,readFileSync(new URL(messageOwnerTarget,root),'utf8'));
  for(const [part,from,to] of [
    ['developer.ts',"block['toolName'].length === 0","block['toolName'].length < 2"],
    ['message-sources.ts',"[data['message']]","[data['source']]"],
    ['sources.ts',"event.type === 'developer/message'","event.type === 'other/message'"],
    ['codec.ts','  assertV4SourceRowAdmission(row)\n  assertV4RetiredSyntax(row)','  assertV4RetiredSyntax(row)\n  assertV4SourceRowAdmission(row)'],
  ]){
    const p=messageOwnerSources.find(s=>s.endsWith('/'+part)),s=inputs.get(p);assert.ok(s.includes(from),from);
    assert.throws(()=>messageOwnerContract(new Map(inputs).set(p,s.replace(from,to))),/source contracts/);
  }
});
test('V4 storage invokes hard validation before envelope/recovery and checks sources on the accepted artifact',()=>{
  function owner(path,name,contains){
    const doc=ts.createSourceFile(path,reference(path),ts.ScriptTarget.Latest,true);let result;
    function walk(n){if((ts.isMethodDeclaration(n)||ts.isFunctionDeclaration(n))&&n.name?.text===name&&(!contains||n.body?.getText(doc).includes(contains)))result=n;ts.forEachChild(n,walk);}
    walk(doc);assert.ok(result,name);return result.body.statements.map(s=>s.getText(doc));
  }
  const jsonl='packages/session/session-persistence-jsonl/src/format.ts',sql='packages/session/session-persistence-sqlite/src/codec.ts';
  const scan=owner(jsonl,'consumeEventLine'),hard=scan.findIndex(s=>s.includes('assertV4RowAdmission(decoded, KNOWN_SESSION_EVENT_TYPES)'));
  assert.ok(hard>=0&&hard<scan.findIndex(s=>s.startsWith('if (this.issue !== undefined)')));
  const finish=owner(jsonl,'finish');assert.ok(finish[0].includes('this.restore.finish()')||finish[1].includes('this.restore.finish()'));
  assert.ok(finish.some(s=>s.includes('assertReleasedV4Relationships(artifact, KNOWN_SESSION_EVENT_TYPES)')));
  assert.deepEqual(owner(sql,'decodeEvent').map(s=>s.trim().split('(')[0]),['assertV4RowAdmission','return decodeEnvelope']);
  const sqliteRoot='packages/session/session-persistence-sqlite/src/';
  const inline=owner(sqliteRoot+'sqlite.ts','read','restoreReleasedV4Artifact');
  const decode=inline.findIndex(s=>s.includes('decoded.push(decodeEvent(decodeRow(row)))'));
  const restore=inline.findIndex(s=>s.startsWith('if (stored.complete)')&&s.includes('restoreReleasedV4Artifact('));
  assert.ok(decode>=0&&restore>decode&&inline.findIndex(s=>s.includes('validateStoredEvents(header, decoded'))>restore);
  const archive=owner(sqliteRoot+'cold.ts','scanArchive').find(s=>s.startsWith('try {')&&s.includes('restoreReleasedV4Artifact('));
  assert.ok(archive.indexOf('events.push(decodeEvent(value))')>=0&&archive.indexOf('restoreReleasedV4Artifact(')>archive.indexOf('events.push(decodeEvent(value))'));
  const {cases,labels,expected}=messageOwnerCases(manifest);
  assert.equal(cases.length,194);assert.equal(cases.filter(c=>c.stored).length,187);assert.equal(cases.filter(c=>c.accepted).length,8);
  const at=s=>expected[labels.indexOf(s)];
  assert.match(at('assistant stream precedes source').stored,/tool-removal requires developer role/);
  assert.match(at('later hard error in second item agent/inbox/spliced').stored,/developer role must occur together/);
  assert.match(at('defer before retired header').stored,/deferLoading must be true/);
  assert.equal(at('accepted missing source agent/inbox/spliced').stored,null);
  assert.equal(at('accepted missing source agent/inbox/spliced').accepted,'format v4 message requires a producer-owned source kind');
  assert.equal(at('later hard error wins agent/inbox/spliced').accepted,'developer/message turn must be positive');
});
