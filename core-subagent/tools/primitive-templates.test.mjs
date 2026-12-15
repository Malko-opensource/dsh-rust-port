import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import test from 'node:test';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {firstPassModule} from './first-pass.mjs';
import {units} from './language.mjs';
import {primitiveTemplateSites} from './primitive-templates.mjs';
import {referenceBytes} from './reference-values.mjs';

const path='packages/ui/example/src/format.ts';
const fixture=[
  'import type { Other } from "./missing";',
  'const mark = "local";',
  'export interface Input { get text(): string; ready?: boolean; }',
  'function fmt(text: string, n: number, ok: boolean, v: null|string|undefined) {',
  '  return `\\uD800${text}/${n}/${ok}/${v}/${text}\\uDFFF`;',
  '}',
  'function desc(x: Input){ console.log(`first:${x.text},second:${x.text},ready:${x.ready}`); }',
  'function shadow(x:string){ {const x = {}; console.log(`${x}`)} }',
  'function unsupported(x:any, b:symbol, y:Other){ return [`${x}`,`${b}`,`${y}`,`${x as string}`,String.raw`tag:${x}`]; }',
].join('\n');
const originalPaths=['packages/client/ui-theme/src/boot-theme.ts','packages/session/session-format/src/json.ts'];
const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
function pinned(){
  const rows=JSON.parse(read('inventory/all-files.json')).files;
  return originalPaths.map(path=>[path,referenceBytes({path,gitBlob:rows.find(r=>r.path===path).blob,source:'upstream/adapters/'+path})]);
}
test('partial templates preserve typed reads, cooked UTF-16, repeated getters and prior ownership',()=>{
  const r=primitiveTemplateSites(path,fixture);
  assert.equal(r.sites.length,2);
  assert.deepEqual(r.sites.map(s=>s.function?.name),['fmt',undefined]);
  assert.deepEqual(r.sites[0].function.reads,[0,1,2,3,0]);
  assert.deepEqual(r.sites[0].head,[0xd800]);
  assert.deepEqual(r.sites[0].slots.at(-1).tail,[0xdfff]);
  assert.deepEqual(r.sites[1].slots.map(s=>s.kinds),[['text'],['text'],['boolean','undefined']]);
  assert.deepEqual(primitiveTemplateSites(path,fixture,{occupied:[r.sites[1].range]}).sites.map(s=>s.id),[r.sites[0].id]);
  assert.equal(primitiveTemplateSites(path,fixture,{ownedFunctions:['fmt']}).sites.length,1);
  const module=firstPassModule({path,track:'runtime'},Buffer.from(fixture),new Map());
  assert.equal(module.fragments.find(f=>f.kind==='primitive-template-expressions').sites.length,2);
  assert.ok(module.fragments.some(f=>f.kind==='local-primitive-constants'));
  for (const [p,bytes] of pinned()) {
    const compiled=primitiveTemplateSites(p,bytes);
    assert.equal(compiled.sites.length,p===originalPaths[0]?3:8);
    const tree=ts.createSourceFile(p,bytes.toString(),ts.ScriptTarget.Latest,true);
    for(const s of compiled.sites){
      assert.ok(tree.text.slice(...s.range).startsWith('`'));
      assert.ok(s.slots.every(slot=>slot.range[0]>s.range[0]&&slot.range[1]<s.range[1]));
    }
  }
});

const kinds={text:'Text',number:'Number',boolean:'Boolean',null:'Null',undefined:'Undefined'};
function input(kind,index){
  if(kind==='text')return ['','\ud800','\u0000💡\udfff'][index%3];
  if(kind==='number')return [-0,NaN,Infinity,-Infinity,1e-7,1e-6,1e20,1e21,0.1][index%9];
  if(kind==='boolean')return index%2===0;
  if(kind==='null')return null;
  return undefined;
}
function native(value,kind){
  if(kind==='text')return 'vec!['+units(value).join(',')+']';
  if(kind==='boolean')return String(value);
  if(kind==='number'){
    const bits=Buffer.alloc(8);bits.writeDoubleBE(value);
    return 'f64::from_bits(0x'+bits.toString('hex')+')';
  }
  return '()';
}
function assertion(src,site,idx,fail){
  const calls=[],args=[],readers=[];
  let script=src.slice(...site.range), offset=site.range[0];
  const slots=site.slots.filter(s=>s.kinds);
  for(let i=slots.length-1;i>=0;i--){
    const [start,end]=slots[i].range;
    script=script.slice(0,start-offset)+'read('+i+')'+script.slice(end-offset);
  }
  for(const [i,s] of slots.entries()){
    const type=s.kinds[(idx+i)%s.kinds.length], value=input(type,idx+i);
    args.push(value);
    let expr=native(value,type);
    if(s.kinds.length>1)expr=s.kinds.map(k=>kinds[k]).join('Or')+'::'+kinds[type]+(expr==='()'?'':'('+expr+')');
    readers.push('|| { order.borrow_mut().push('+i+'usize); '+(i===fail?'Err('+i+'usize)':'Ok('+expr+')')+' }');
  }
  let expected;
  try {
    const result=runInNewContext(script,{read(i){calls.push(i);if(i===fail)throw Error('operand');return args[i];}});
    expected='Ok(vec!['+units(result).join(',')+'])';
  } catch(error) {if(error.message!=='operand')throw error;expected='Err('+fail+'usize)';}
  return '{ let order = std::cell::RefCell::new(Vec::<usize>::new());\n'+
    'assert_eq!('+site.id+'::<usize>('+readers.join(', ')+'), '+expected+');\n'+
    'assert_eq!(order.into_inner(),vec!['+calls.map(i=>i+'usize').join(',')+']); }';
}

function wholeAssertion(source, site, sample) {
  const fn=site.function, original=source.slice(...fn.range);
  const declaration=ts.createSourceFile('entry.ts',original,ts.ScriptTarget.Latest,true).statements[0];
  let expression=original.replace(/^export\s+(?:default\s+)?/,'');
  if (!ts.isFunctionDeclaration(declaration) && !original.includes('=>')) expression='({'+original+'})['+JSON.stringify(fn.name)+']';
  const js=ts.transpileModule('globalThis.invoke = ('+expression+');', {compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  const ctx={};runInNewContext(js,ctx);
  const args=[], nativeArgs=[];
  for(const [i,p] of fn.params.entries()){
    const k=p.kinds[(sample+i)%p.kinds.length],value=input(k,sample+i);
    args.push(value);
    let arg=native(value,k);
    if(p.kinds.length>1)arg=p.kinds.map(k=>kinds[k]).join('Or')+'::'+kinds[k]+(arg==='()'?'':'('+arg+')');
    nativeArgs.push(arg);
  }
  const expected=units(ctx.invoke(...args));
  return 'assert_eq!(function_'+fn.range[0]+'('+nativeArgs.join(', ')+'), vec!['+expected.join(',')+']);';
}

test('Windows compares lowered templates to original JavaScript with the same read failures and UTF-16 values', {skip:process.platform!=='win32'},()=>{
  const dir=mkdtempSync(join(tmpdir(),'primitive-template-'));
  try {
    const lines=['#![allow(dead_code,unused_imports)]','mod js_text;','mod scalar_ops;'];
    const runs=[];
    for(const [i,[p,raw]] of [[path,fixture],...pinned()].entries()){
      const source=raw.toString(),r=primitiveTemplateSites(p,raw);
      const checks=[];
      for(const s of r.sites){
        for(let index=0;index<9;index++){
          checks.push(assertion(source,s,index,-1));
          if(s.function)checks.push(wholeAssertion(source,s,index));
        }
        for(let fail=0;fail<s.slots.filter(s=>s.kinds).length;fail++)checks.push(assertion(source,s,0,fail));
      }
      lines.push('mod file_'+i+' {',r.code,'pub fn check(){',...checks,'}','}');
      runs.push('file_'+i+'::check();');
    }
    lines.push('fn main(){',...runs,'}');
    for(const name of ['js_text','scalar_ops'])writeFileSync(join(dir,name+'.rs'),read('runtime/src/'+name+'.rs'));
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="primitive-template-probe"\nversion="0.0.0"\nedition="2021"\n[[bin]]\nname="probe"\npath="probe.rs"\n[dependencies]\nserde_json={version="1",features=["raw_value","preserve_order","float_roundtrip"]}\n');
    writeFileSync(join(dir,'probe.rs'),lines.join('\n'));
    execFileSync('cargo',['run','--offline','--quiet','--manifest-path',join(dir,'Cargo.toml')],{stdio:'pipe'});
  } finally { rmSync(dir,{recursive:true,force:true}); }
});
