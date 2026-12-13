import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {systemMessageContract,systemMessageSource,systemMessageSources,systemMessageTarget} from './v4-system-message.mjs';
import {systemMessageCases} from './reference-v4-system-message.mjs';
import {referenceBytes} from './reference-values.mjs';
const root=new URL('../',import.meta.url);
const manifest=JSON.parse(readFileSync(new URL('upstream/translated.json',root)));
const inputs=new Map(systemMessageSources.map(p=>[p,referenceBytes(manifest.adapted.find(x=>x.path===p)).toString()]));
const source=inputs.get(systemMessageSource);
const change=(from,to)=>{
  assert.ok(source.includes(from),from);
  return new Map(inputs).set(systemMessageSource,source.replace(from,to));
};
test('V4 system fields compile the pinned calls, branch order, extension fallback and earlier physical guards',()=>{
  const rust=systemMessageContract(inputs);assert.equal(rust,readFileSync(new URL(systemMessageTarget,root),'utf8'));
  const mime=systemMessageContract(change("'image/gif'","'image/avif'"));
  assert.notEqual(rust,mime);assert.ok(mime.includes('"image/avif"'));
  const ab="positive(data['turn'], 'system/message turn')\n  positive(data['step'], 'system/message step')";
  const ba=ab.split('\n  ').reverse().join('\n  '),swapped=systemMessageContract(change(ab,ba));
  assert.ok(swapped.indexOf('"system/message step"')<swapped.indexOf('"system/message turn"'));
  for(const [from,to] of [
    ['sessionFormatCount }','sessionFormatSafeInteger as sessionFormatCount }'],
    ['value.length === 0','value.length > 1'],['case \'image\': image(block[\'attachment\']); break', "case 'image': image(block['attachment'])"],
    ["if (!Array.isArray(content)) throw new SessionFormatError('format v4 system message requires content array')",''],
    ["const attachment = record(value, 'system image attachment')",'const attachment = value'],
    ["'system/message') return","'different') return"],
  ])assert.throws(()=>systemMessageContract(change(from,to)));
  const sourcePath=systemMessageSources.find(p=>p.endsWith('/message-sources.ts'));
  const changed=new Map(inputs).set(sourcePath,inputs.get(sourcePath).replace("=== 'plugin'","=== 'service'"));
  assert.throws(()=>systemMessageContract(changed),/admission order/);
  const {cases,labels,expected}=systemMessageCases(manifest);
  assert.equal(cases.length,72);assert.equal(cases.filter(c=>c.stored).length,65);
  assert.deepEqual(expected[labels.indexOf('errors in different owners')],{
    direct:{name:'SessionFormatError',message:'format v4 system/message turn must be positive'},
    stored:'format v4 developer/message and developer role must occur together',
  });
  assert.equal(expected[labels.indexOf('abrupt seq coercion')].stored,'Cannot convert object to primitive value');
});
