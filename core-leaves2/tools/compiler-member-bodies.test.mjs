import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import {runInNewContext} from 'node:vm';
import {gunzipSync} from 'node:zlib';
import ts from 'typescript';
import {compilerMemberBodies,verifyCompilerMemberBodies} from './compiler-member-bodies.mjs';
import {units} from './language.mjs';

const blob = value => createHash('sha1').update('blob '+value.length+'\0').update(value).digest('hex');
const K=ts.SyntaxKind;
function fixture(source) {
  const path='fixture.ts', absolute=resolve(tmpdir(),'inferred-members-fixture.ts');
  const options={target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,types:[],strict:true,
    skipLibCheck:true,declaration:true,emitDeclarationOnly:true,noEmitOnError:true};
  const host=ts.createCompilerHost(options), original=host.getSourceFile.bind(host);
  host.getSourceFile=(name,...args)=>name===absolute ? ts.createSourceFile(name,source,options.target,true) : original(name,...args);
  const program=ts.createProgram([absolute],options,host);
  let declaration;
  const emitted=program.emit(undefined,(name,text)=>{if(name.endsWith('.d.ts'))declaration=text;});
  assert.equal(emitted.emitSkipped,false,emitted.diagnostics.map(d=>ts.flattenDiagnosticMessageText(d.messageText,'\n')).join('\n'));
  const raw=Buffer.from(source), project='tsconfig.json',configBlob=blob(Buffer.from('{"compilerOptions":{"strict":true}}'));
  const rows=[{path,project,configBlob,sourceBlob:blob(raw),declaration}], projects=[{path:project,gitBlob:configBlob}];
  const sources=new Map([[path,raw]]), build=(proof=rows)=>compilerMemberBodies(sources,proof,sources,projects);
  const result=build();
  return {build,rows,projects,sources,...result,
    replay:(saved=result.modules,files=result.files)=>verifyCompilerMemberBodies(saved,rows,projects,r=>sources.get(r.path),k=>files.get(k))};
}

test('project-inferred nested call ABIs preserve null, undefined, UTF-16, fresh objects and number bits',()=>{
  const f=fixture(`export const owners={
    newState:()=>({ready:false, value:-0, list:[]}),
    nested:{ first:(a:{x?: string}) => a.x ?? '\\ud800', keep:(v?:string|null)=>v },
    init:()=>null, wrong:(x:number)=>Math.round(x),
  };`);
  assert.deepEqual(f.modules[0].functions.map(v=>v.path.slice(1).join('.')),['newState','nested.first','nested.keep','init']);
  const first=f.modules[0].functions[1],keep=f.modules[0].functions[2],rust=f.files.get(f.modules[0].target);
  assert.equal(first.result,'Vec<u16>');
  assert.equal(keep.parameters[0].rust,'Optional<Nullable<Vec<u16>>>');
  assert.match(rust,/0x8000000000000000/);
  assert.match(rust,/D::Units\(&\[55296\]\)/);
  assert.deepEqual(f.replay(),{bodies:4,sources:1});
});

test('a property overwrite, outer annotation, async/default, captured value and effectful expression retain no body',()=>{
  const f=fixture(`const env='not a parameter'; const extra={z:()=>2};
    export const replaced={one:()=>1,...extra};
    export const annotated:{one:()=>number}={one:()=>1};
    export const partial={
      a:async()=>false,b:(v=env)=>v,c:()=>env,d:(x:{a:number})=>Object.keys(x),
      e:()=>42, nested:{keep:()=>false},
    };`);
  assert.deepEqual(f.modules[0].functions.map(v=>v.path),[['partial','e'],['partial','nested','keep']]);
  assert.equal(f.modules[0].whole,false);
});

test('ambiguous overloads and reordered emitted parameter symbols cannot supply a callable ABI',()=>{
  const f=fixture('export const c={pick(left:number,right:string){return left;}};');
  assert.equal(f.modules[0].functions.length,1);
  const compiler=f.rows[0], signature='pick(left: number, right: string): number;';
  assert.ok(compiler.declaration.includes(signature));
  const alternate=declaration=>f.build([{...compiler,declaration}]).coverage.bodies;
  assert.equal(alternate(compiler.declaration.replace(signature,signature+' pick(left: string, right: string): string;')),0);
  assert.equal(alternate(compiler.declaration.replace(signature,'pick(right: number, left: string): number;')),0);
});

test('a stale source, project, method signature or Rust module index cannot pass replay',()=>{
  const f=fixture('export const c={a:()=>1};');
  assert.throws(()=>f.build([{...f.rows[0],sourceBlob:'0'.repeat(40)}]),/evidence/);
  assert.throws(()=>f.build([{...f.rows[0],configBlob:'0'.repeat(40)}]),/evidence/);
  assert.throws(()=>f.replay([{...f.modules[0],functions:[]}]),/proof mismatch/);
  const files=new Map(f.files);
  files.set('runtime/src/compiler_members/mod.rs','');
  assert.throws(()=>f.replay(f.modules,files),/Rust mismatch/);
});

const contents = name => readFileSync(new URL('../'+name,import.meta.url));
function findImplementation(file, item) {
  let result;
  function visit(node) {
    if (node.getStart(file)===item.sourceRange[0] && node.end===item.sourceRange[1] &&
        (ts.isArrowFunction(node) || ts.isMethodDeclaration(node) || ts.isFunctionExpression(node))) result=node;
    else ts.forEachChild(node,visit);
  }
  visit(file);
  assert.ok(result,item.path.join('.'));
  return result;
}

function originalBody(node) {
  const fn='function member('+node.parameters.map(p=>p.name.getText()).join(',')+') '+
    (ts.isBlock(node.body) ? node.body.getText() : '{return ('+node.body.getText()+');}');
  const js=ts.transpileModule(fn,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  // Only a previously checked closed expression runs. No enclosing imports or initialization run.
  return runInNewContext(js+'\nmember',Object.create(null),{timeout:1000});
}

function sampleParameter(text, source, seed) {
  const alias=ts.createSourceFile('sample.ts','type T = '+text,ts.ScriptTarget.Latest,true).statements[0];
  function build(n) {
    if (ts.isParenthesizedTypeNode(n) || ts.isTypeOperatorNode(n)) return build(n.type);
    if (ts.isArrayTypeNode(n)) return [];
    if (ts.isTypeReferenceNode(n)) {
      if(n.typeName.getText()==='NoInfer') return build(n.typeArguments[0]);
      const decl=source.statements.find(s=>s.name?.text===n.typeName.getText() &&
        (ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s)));
      assert.ok(decl,'missing comparable pinned type '+n.getText());
      return build(decl.type ?? decl);
    }
    if (ts.isInterfaceDeclaration(n) || ts.isTypeLiteralNode(n))
      return Object.fromEntries(n.members.filter(p=>!p.questionToken).map(p=>[p.name.text,build(p.type)]));
    if (ts.isUnionTypeNode(n)) {
      const nullable=n.types.find(t=>ts.isLiteralTypeNode(t)&&t.literal.kind===K.NullKeyword);
      if (nullable && (seed===0 || !n.types.some(t=>t.kind===K.StringKeyword))) return null;
      return build(n.types.find(t=>t.kind!==K.UndefinedKeyword && t!==nullable));
    }
    if (ts.isLiteralTypeNode(n)) {
      if(n.literal.kind===K.NullKeyword)return null;
      if(ts.isStringLiteral(n.literal))return n.literal.text;
      if(ts.isNumericLiteral(n.literal))return Number(n.literal.text);
      return n.literal.kind===K.TrueKeyword;
    }
    if (n.kind===K.NumberKeyword)return [0,-0,NaN,Infinity][seed];
    if (n.kind===K.StringKeyword)return ['', '', '\ud800', 'value'][seed];
    if (n.kind===K.BooleanKeyword)return seed%2!==0;
    throw Error('Add an ABI-aware source sample for '+n.getText());
  }
  return build(alias.type);
}

function valueCode(v) {
  if (v===null)return 'Value::Null';
  if (typeof v==='number'){
    const bytes=Buffer.alloc(8);bytes.writeDoubleBE(v);
    return 'Value::Number(f64::from_bits(0x'+bytes.toString('hex')+'))';
  }
  if (typeof v==='boolean')return 'Value::Bool('+v+')';
  if (typeof v==='string')return 'Value::Text(vec!['+units(v).join(', ')+'])';
  if (Array.isArray(v))return 'Value::Array(Rc::new(RefCell::new(vec!['+v.map(valueCode).join(', ')+'])))';
  const fields=Object.keys(v).map(k=>'o.set(vec!['+units(k).join(', ')+'], '+valueCode(v[k])+');');
  return '{let mut o = Object::default(); '+fields.join(' ')+' Value::Object(Rc::new(RefCell::new(o)))}';
}
function argCode(v, type) {
  if (type==='Value')return valueCode(v);
  if (type==='Nullable<Vec<u16>>')return v===null ? 'Nullable::Null' : 'Nullable::Value(vec!['+units(v).join(', ')+'])';
  throw Error('Add Windows comparison for inferred parameter ABI '+type);
}
const probePrelude=`use std::{cell::RefCell, rc::Rc};
use ported_runtime::data_values::{Value,Object};
use ported_runtime::compiler_members::{self as owners,Null,Nullable};
trait Slot { fn slot(self)->Value; }
impl Slot for Value { fn slot(self)->Value{self} }
impl Slot for Null { fn slot(self)->Value{Value::Null} }
impl Slot for Nullable<Vec<u16>> { fn slot(self)->Value { match self {Self::Null=>Value::Null,Self::Value(v)=>Value::Text(v)} } }
fn same(a:&Value,b:&Value)->bool {
    match (a,b) {
        (Value::Array(a),Value::Array(b))=>Rc::ptr_eq(a,b),
        (Value::Object(a),Value::Object(b))=>Rc::ptr_eq(a,b),
        _=>false,
    }
}
fn equal(a:&Value,b:&Value)->bool {
    match (a,b) {
        (Value::Number(a),Value::Number(b))=>a.to_bits()==b.to_bits(),
        (Value::Text(a),Value::Text(b))=>a==b,
        (Value::Bool(a),Value::Bool(b))=>a==b,
        (Value::Null,Value::Null)=>true,
        (Value::Array(a),Value::Array(b))=>{let(a,b)=(a.borrow(),b.borrow());a.len()==b.len()&&a.iter().zip(b.iter()).all(|(x,y)|equal(x,y))},
        (Value::Object(a),Value::Object(b))=>{let(a,b)=(a.borrow(),b.borrow());a.own_keys()==b.own_keys()&&a.own_keys().iter().all(|k|equal(a.get(k).unwrap(),b.get(k).unwrap()))},
        _=>false,
    }
}`;

test('Windows compares each published native member with its original expression including allocation identity', {
  skip:process.platform!=='win32',timeout:600000,
},()=>{
  const {compilerMembers:rows,originalProjectBuild:build}=JSON.parse(contents('upstream/translated.json'));
  assert.ok(rows.length);
  const typeInputs=contents(build.typeInputs.target);
  assert.equal(createHash('sha256').update(typeInputs).digest('hex'),build.typeInputs.hash);
  const projects=JSON.parse(gunzipSync(typeInputs)).projects;
  assert.equal(verifyCompilerMemberBodies(rows,projects,build.projects,r=>contents(r.source),contents).sources,rows.length);
  const probes=[];
  for(const row of rows){
    const raw=contents(row.source);
    assert.equal(blob(raw),row.gitBlob);
    assert.match(row.module,/^members_[a-f0-9]{16}$/);
    const source=ts.createSourceFile(row.path,raw.toString(),ts.ScriptTarget.Latest,true);
    for(const item of row.functions){
      assert.match(item.rustName,/^member_[a-f0-9]{16}$/);
      const fn=originalBody(findImplementation(source,item));
      for(const seed of item.parameters.length?[0,1,2,3]:[0]){
        const args=item.parameters.map(p=>sampleParameter(p.type,source,seed));
        const expected=fn(...args),second=fn(...args);
        const bindings=args.map((v,i)=>'let arg'+i+' = '+argCode(v,item.parameters[i].rust)+';');
        const call='owners::'+row.module+'::'+item.rustName+'('+args.map((_,i)=>'&arg'+i).join(',')+').unwrap().slot()';
        const id=row.path+'#'+item.path.join('.')+' '+seed;
        const identity=expected!==null && typeof expected==='object' && expected===second;
        probes.push('{'+bindings.join('\n')+' let a='+call+'; let b='+call+'; assert!(equal(&a,&'+valueCode(expected)+'),'+
          JSON.stringify(id)+'); assert_eq!(same(&a,&b),'+identity+','+JSON.stringify(id)+');}');
      }
    }
  }
  const dir=mkdtempSync(join(tmpdir(),'inferred-member-comparison-'));
  const runtime=fileURLToPath(new URL('../runtime/',import.meta.url));
  try {
    mkdirSync(join(dir,'src'));
    writeFileSync(join(dir,'Cargo.toml'),'[package]\nname="inferred-member-comparison"\nversion="0.0.0"\nedition="2021"\n'+
      '[dependencies]\nported-runtime={path='+JSON.stringify(runtime.replaceAll('\\','/'))+'}\n');
    writeFileSync(join(dir,'src/main.rs'),probePrelude+'\nfn main(){\n'+probes.join('\n')+'\n}');
    const run=spawnSync('cargo',['run','--offline','--quiet'],{cwd:dir,encoding:'utf8',timeout:560000,maxBuffer:16*1024*1024,
      env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR??join(runtime,'target')}});
    assert.equal(run.status,0,run.error?.message??run.stderr);
  } finally {rmSync(dir,{recursive:true,force:true});}
});
