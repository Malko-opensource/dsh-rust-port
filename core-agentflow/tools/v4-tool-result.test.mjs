import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {toolResultSources,toolResultSource,toolResultTarget,toolResultContract} from './v4-tool-result.mjs';
import {toolResultCases} from './reference-v4-tool-result.mjs';
import {referenceBytes} from './reference-values.mjs';

const root=new URL('../',import.meta.url);
const manifest=JSON.parse(readFileSync(new URL('upstream/translated.json',root)));
const inputs=new Map(toolResultSources.map(p=>[p,referenceBytes(manifest.adapted.find(r=>r.path===p)).toString()]));
const role=toolResultSources.find(p=>p.endsWith('/tool-role.ts'));
function change(path,from,to){
  const source=inputs.get(path);
  assert.ok(source.includes(from),from);
  return new Map(inputs).set(path,source.replace(from,to));
}

test('V4 result fields regenerate from the pinned JS owners and reject unreviewed semantic changes',()=>{
  assert.equal(toolResultContract(inputs),readFileSync(new URL(toolResultTarget,root),'utf8'));
  const suffix='isError must be boolean when present';
  assert.ok(toolResultContract(change(role,suffix,'expected a boolean flag')).includes('expected a boolean flag'));
  assert.ok(toolResultContract(change(toolResultSource,'invalid V4 not-started fork result','new fork diagnostic')).includes('new fork diagnostic'));
  for(const [path,from,to] of [
    [role,'error metadata for a non-error tool result`)', 'error metadata for a non-error tool result`).cause'],
    [role,"if (role !== 'tool')","if (role === 'tool')"],
    [role,"const sourceCallId = isSessionFormatJsonObject(source)", "const sourceCallId = !isSessionFormatJsonObject(source)"],
    [role,'{ SessionFormatError,','{ OtherError as SessionFormatError,'],
    [toolResultSource,'sequence >= row[\'seq\']','sequence > row[\'seq\']'],
    [toolResultSource,"message['id'].slice(prefix.length)","message['id'].slice(2)"],
    [toolResultSource,'sourceEventSeqs.length !== 1','sourceEventSeqs.length > 1'],
    [toolResultSources.find(p=>p.endsWith('/codec.ts')),'assertV4ToolResultMessage(event)\n  assertV4ForkResult(event)','assertV4ForkResult(event)\n  assertV4ToolResultMessage(event)'],
  ])assert.throws(()=>toolResultContract(change(path,from,to)),/Unsupported|Unreviewed/);
});

test('pinned physical, native first-class and fork-only guards use their original validation order',()=>{
  const {cases,expected,labels}=toolResultCases(manifest);
  assert.equal(cases.length,126);assert.equal(cases.filter(c=>c.stored).length,118);
  assert.deepEqual(['message','fork','stored'].map(k=>expected.filter(e=>e[k]).length),[65,74,101]);
  const at=label=>expected[labels.indexOf(label)];
  assert.deepEqual(at('replacement'),{message:null,fork:null,stored:null});
  assert.deepEqual(at('lone-surrogate call'),{message:null,fork:null,stored:null});
  assert.match(at('role precedes attribution').stored,/developer role must occur together/);
  assert.match(at('role precedes attribution').message.message,/requires a tool-role message/);
  assert.equal(at('wrong name').fork.message,'invalid V4 not-started fork result');
  assert.equal(at('empty call accepted by fork owner only').fork,null);
  assert.match(at('empty call accepted by fork owner only').message.message,/toolCallId matching/);
  assert.ok(at('lossless direct diagnostic').message.message.includes('\ud800'));
});
