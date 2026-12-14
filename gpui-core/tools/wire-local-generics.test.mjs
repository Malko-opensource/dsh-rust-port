import assert from 'node:assert/strict';
import test from 'node:test';
import {readFileSync} from 'node:fs';
import {wireRecords} from './wire-records.mjs';
import {referenceBytes} from './reference-values.mjs';
import {root} from './convert.mjs';

test('local concrete DTOs substitute type positions and retain Rust field metadata',()=>{
  const source=`
    type T=number;
    interface Wrap<T>{readonly T:T; value?:readonly T[]}
    type Inner={label:string};
    export type Result=Wrap<Inner>;
    export interface Extended extends Wrap<string>{count:T}
    export type Nested=Wrap<Wrap<boolean>>;
    export type Dictionary=Wrap<Record<string,Inner>>;
  `;
  const model=wireRecords('types.ts',source);
  assert.equal(model.whole,true);
  assert.deepEqual(model.types,['Result','Extended','Nested','Dictionary']);
  assert.match(model.code,/pub f_T: T_Inner,/);assert.match(model.code,/MaybeMissing<Vec<T_Inner>>/);
  assert.match(model.code,/pub f_T: WireText,/);assert.match(model.code,/pub f_count: T_T,/);
  assert.match(model.code,/wire::WireMap<T_Inner>/);
  assert.ok(model.fields.get('Extended').some(f=>f.member.name.text==='T'&&f.target==='WireText'));
});
test('open bounds, nested binders, recursion, namespace merges and augmented templates remain pending',()=>{
  const rejected=[
    'interface Box<T>{value:T;next?:Box<T>} export type R=Box<string>',
    'interface Box<T>{value:Hidden} type Hidden=Box<boolean>;export type R=Box<string>',
    'interface Box<T>{value:T} namespace Box{export type Item=number} export type R=Box<string>',
    'namespace N{export interface Box<T>{value:T}} export type R=N.Box<string>',
    'interface A{a:string} interface B{b:string} interface Box<T extends A>{value:T} export type R=Box<B>',
    'interface Box<T>{get:<T>(x:T)=>T} export type R=Box<string>',
    'type Box<T>={value:{[T in "a"]:T}}; export type R=Box<string>',
    'interface Box<T>{value:T} interface Box<T>{extra:number} export type R=Box<string>',
    'interface T<X>{x:X} interface Box<T>{value:T<string>} export type R=Box<boolean>',
    'interface Box<T>{value:T} export type R=Box<unknown>',
    'interface Box<T extends -1>{value:T} export type R=Box<-2>',
    'interface Phantom<T>{x:boolean} export type R=Phantom<Missing>',
  ];
  for(const s of rejected)assert.ok(!wireRecords('types.ts',s)?.types.includes('R'),s);
  const src='interface Box<T>{field:T};interface Payload {id:number};export type R=Box<Payload>';
  for(const name of ['Box','Payload'])assert.ok(!wireRecords('types.ts',src,undefined,undefined,undefined,n=>n===name)?.types.includes('R'));
});
test('the pinned feedback results retain boolean tagging and the three error payloads',()=>{
  const manifest=JSON.parse(readFileSync(root+'/upstream/translated.json','utf8'));
  const row=manifest.recordsOnWire.find(r=>r.path==='packages/feedback/message-feedback/src/types.ts');
  const raw=referenceBytes(row).toString();
  const category=manifest.recordsOnWire.find(r=>r.path==='packages/feedback/command-feedback/src/types.ts');
  const inputs=new Map([['@deepseek-ai/dsh-command-feedback/types#FeedbackCategory','crate::wire_records::'+category.module+'::T_FeedbackCategory']]);
  for(const [spec,name] of [[null,'MessageFeedbackVersion'],['@deepseek-ai/dsh-llm/types','MessageId'],['@deepseek-ai/dsh-session/types','SessionId']]){
    const owner=manifest.branded.find(r=>r.types.some(t=>t.name===name));
    inputs.set(spec+'#'+name,'crate::brands::'+owner.module+'::T_'+name);
  }
  const types=wireRecords(row.path,raw,(spec,name)=>inputs.get(spec+'#'+name));
  // The generic success and rejected declarations remain open across applications.
  // Distinct error unions must never become an untyped serde_json::Value.
  assert.ok(!types.types.includes('MessageFeedbackSuccess')&&!types.types.includes('MessageFeedbackRejected'));
  for(const owner of ['MessageFeedbackListResult','MessageFeedbackPutResult','MessageFeedbackDeleteResult'])assert.ok(types.types.includes(owner));
  assert.match(types.code,/tagged_wire_union!\(T_MessageFeedbackDeleteResult, "ok", bool/);
  assert.match(types.code,/T_MessageFeedbackSessionNotFound/);
  assert.match(types.code,/T_MessageFeedbackVersionConflict/);
});
