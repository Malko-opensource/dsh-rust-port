import test from 'node:test';
import './public-record-dataflow.test.mjs';
import assert from 'node:assert/strict';
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {publicRecordParity} from './public-record-consumers-parity.mjs';
import {publicTypeCompositions} from './public-type-compositions.mjs';
import {publicRecordConsumers} from './public-record-consumers.mjs';

const model='export type Mode="on"|"off";export interface Operation{mode:Mode; url?:string|undefined; enabled:boolean}';
const templates=[
  'const labels={yes:"Y",no:"N",open:"O"};type Key=keyof typeof labels;',
  'type Local=string|{readonly en:string;readonly [locale:string]:string};',
  'export type Text=(s:Key,options?:number)=>Local;',
  'export interface Button{label:Local};export interface Display{buttons:readonly Button[];current:Local;detail?:Local};',
].join('\n');
const body=[
  'import type {Operation,Mode} from "./model.ts";import type {Text,Button,Display} from "./templates.ts";',
  'export function button(text:Text):Button{return {label:text("open")}}',
  'export function step(op:Operation):"yes"|"no"{if(op.mode==="off")return "no";return op.enabled?"yes":"no"}',
  'export function flow(op:Operation,text:Text):Display{const condition=step(op)==="yes"&&op.url!==undefined;const buttons:Button[]=[];if(condition)buttons.push({label:text("open")});if(op.enabled)buttons.push(button(text));return {buttons,current:text(step(op)),...condition?{detail:text("yes")}:{}}}',
  'export function buttons(op:Operation,text:Text):Button[]{const items:Button[]=[];if(op.url!==undefined)items.push(button(text));return items}',
  'export function validate(v:unknown):Mode{if(v!=="on"&&v!=="off"){throw new TypeError("bad mode")}return v}',
  'export function identity(v:Operation):Operation{return v}',
  'export function current(v:Operation):string|undefined{return v.url}',
].join('\n');
function build(b=body,t=templates,occupied=new Map()){
  const sources=new Map([['model.ts',model],['templates.ts',t],['consumer.ts',b]]);
  const types=publicTypeCompositions(sources,{}, {candidates:new Set(['model.ts'])});
  const result=publicRecordConsumers(sources,types,{eligible:new Set(['consumer.ts']),occupied});
  return {types,result,m:result.modules.get('consumer.ts')};
}
test('record references use live generated getters and optional fields read as undefined',()=>{
  const {m}=build();assert.equal(m.whole,false);
  assert.deepEqual(m.functions.map(f=>f.name).sort(),['button','buttons','current','flow','identity','step','validate']);
  assert.match(m.rust,/F_identity[^\n]*arg\.clone\(\)/);assert.match(m.rust,/MaybeMissing::Present\(v\) => v/);
  assert.match(m.rust,/MaybeMissing::Present\(crate::public_types::MaybeUndefined::Undefined\)/);
  assert.ok(m.dependencies.includes('model.ts')&&m.dependencies.includes('templates.ts'));
  assert.deepEqual(m.functions.find(f=>f.name==='flow').callees.sort(),['button','step']);
  assert.match(m.rust,/F_button\(callback\)\?/);assert.match(m.rust,/F_step\(arg\)\.0/);
});
test('callback factories verify lexical key unions, closed data, shapes and local function bindings',()=>{
  for(const [from,to]of [['text("open")','text("outside")'],['{label:text("open")}','{typo:text("open")}'],
    ['{label:text("open")}','{__proto__:text("open")}'],['text("open")','text?.("open")']]){
    assert.ok(!build(body.replace(from,to)).m.functions.some(f=>f.name==='button'));
  }
  const r=build(body,templates.replace('type Local=string|{readonly en:string;readonly [locale:string]:string}', 'type Local=unknown'));
  assert.ok(!r.m.functions.some(f=>f.kind.includes('factory')||f.kind.includes('builder')));
  for(const variant of [body.replace('const condition=','const button=()=>null;const condition='),
    body.replace('...condition?{detail:text("yes")}:{}','...condition?{current:text("yes")}:{}'),
    body.replace('buttons.push(button(text))','buttons.unshift(button(text))')]){
    assert.ok(!build(variant).m.functions.some(f=>f.name==='flow'));
  }
  const noButton=build(body,templates,new Map([['consumer.ts',new Set(['button'])]])).m;
  assert.ok(!noButton.functions.some(f=>['button','buttons','flow'].includes(f.name)));
});
test('literal guard and switch exhaustiveness follow original domains and errors',()=>{
  const only=body.split('\n')[0]+'\n'+body.split('\n').find(s=>s.startsWith('export function validate'));
  assert.equal(build(only).m.whole,false);
  assert.equal(build(only+';import "./init.ts"').m.whole,false);
  assert.equal(build(only.replace('v!=="off"','v!=="other"')).m,undefined);
  assert.equal(build(only+';const TypeError=foreign;').m,undefined);
  const sw='import type {Operation} from "./model.ts";export function label(op:Operation):"yes"|"no"{switch(op.mode){case "on":return "yes";case "off":return "no";default: return other(op.mode)}}';
  assert.equal(build(sw).m.functions[0].kind,'record-branch');
  assert.equal(build(sw.replace('case "off":return "no";','')).m,undefined);
  assert.equal(build(sw.replace('op.mode','op.url')).m,undefined);
});
test('Windows compares each published consumer against pinned TypeScript including callback identities and evaluation order',{skip:process.platform!=='win32'},()=>{
  const manifest=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url),'utf8'));
  const probe=publicRecordParity(manifest);assert.ok(probe.functions&&probe.inputs.length>probe.functions);
  const dir=mkdtempSync(join(tmpdir(),'native-public-consumer-'));
  try{
    mkdirSync(join(dir,'src'));writeFileSync(join(dir,'src','main.rs'),probe.source);
    const runtime=fileURLToPath(new URL('../runtime',import.meta.url)).replaceAll('\\','/');
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="public_consumer_parity"\nversion="0.0.1"\nedition="2021"\n[dependencies]\nported-runtime={path='+JSON.stringify(runtime)+'}\nserde_json="1"\n');
    const run=spawnSync('cargo',['run','--quiet','--offline'],{cwd:dir,input:JSON.stringify(probe.inputs),encoding:'utf8',timeout:300000,maxBuffer:64*1024*1024});
    assert.equal(run.status,0,run.error?.message??run.stderr);
    assert.deepEqual(JSON.parse(run.stdout),probe.expected);
  }finally{rmSync(dir,{recursive:true,force:true});}
});

test('composition proofs are bound to the original owner bytes',()=>{
  const sources=new Map([['model.ts',model],['consumer.ts',body]]),types=publicTypeCompositions(sources,{}, {candidates:new Set(['model.ts'])});
  sources.set('model.ts',model.replace('enabled:boolean','enabled:number'));
  assert.throws(()=>publicRecordConsumers(sources,types),/Stale composed record input/);
});

test('factory members use the actual composed literal type of an imported generic argument',()=>{
  const t=templates+'export interface Entry<T extends string>{kind:T; label:Local};';
  const f=body.split('\n')[0]+'import type {Entry} from "./templates.ts";export function entries(text:Text):readonly Entry<Mode>[]{return [{kind:"on",label:text("open")}]};';
  const m=build(f,t).m;assert.match(m.rust,/::T_Mode::from_units/);
  assert.equal(build(f.replace('kind:"on"','kind:"other"'),t).m,undefined);
});
