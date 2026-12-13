import test from 'node:test';
import assert from 'node:assert/strict';
import {posix} from 'node:path';
import {root} from './convert.mjs';
import {clientSurfaceLinks,sourceScopeImports} from './client-surface-links.mjs';
import {clientDeclaration} from './client-values.mjs';
import {browserCompilerEnvironment,browserCompilerSnapshot} from './browser-compiler-environment.mjs';

test('a shared compiler snapshot keeps declarations local to each publication pass',async()=>{
  const ts=(await import('typescript')).default;
  const snapshot=browserCompilerSnapshot();
  const entry='app/src/client-types/snapshot-check.d.ts';
  const dependency='app/src/client-types/snapshot-value.d.ts';
  const nodes=new Map([[entry,{target:entry,declaration:"import type {Value} from './snapshot-value.js'; export type Result=Value['ready'];"}]]);
  const check=declaration=>{
    const generated=new Map([[dependency,declaration]]);
    const {host,options}=browserCompilerEnvironment(root,generated,nodes,{},snapshot);
    return ts.getPreEmitDiagnostics(ts.createProgram([posix.join(root,entry)],options,host)).map(diag=>diag.code);
  };
  assert.deepEqual(check('export interface Value {ready:boolean}'),[]);
  assert.deepEqual(check('export interface Value {removed:boolean}'),[2339]);
  assert.deepEqual(check('export interface Value {ready:boolean}'),[]);
});

test('the emitted type graph retains an explicit source augmentation import without loading its implementation',()=>{
  const original='import type {} from "./registration.ts";import type {Registry} from "./types.ts";export type Name=Registry["name"];';
  const decl='import type {Registry} from "./types.ts";export type Name=Registry["name"];';
  const result=sourceScopeImports('model.ts',original,decl);
  assert.deepEqual(result.imports,['./registration.ts']);
  assert.equal(sourceScopeImports('model.ts',original,result.declaration),undefined);
  assert.equal(clientDeclaration('model.d.ts',result.declaration),result.declaration);
  const modules=new Map([['model.ts',original],['registration.ts','import type {Registry} from "./types.ts";declare module "./types.ts" { interface Registry { name:string } }'],['types.ts','export interface Registry {}']]);
  const rows=clientSurfaceLinks({root,sources:modules,values:[{path:'model.ts',target:'app/src/client-modules/model.js'}],anchors:new Map(),generated:new Map(),
    resolve:(spec,path)=>spec.startsWith('.')?posix.join(posix.dirname(path),spec):undefined});
  assert.ok(rows.some(r=>r.path==='model.ts'&&r.implementation));
  assert.ok(rows.some(r=>r.path==='registration.ts'&&r.augments));
});

test('completed browser implementations link their original signatures to concrete, checked type owners',()=>{
  const sources=new Map(Object.entries({
    'a/use.ts':"import type {Input} from './input.ts'; export function select(value:Input):Input {return value;}",
    'a/input.ts':"import type {Key} from '@fixture/keys'; export interface Input {readonly key:Key}",
    'a/wrong.ts':"import type {Missing} from '@fixture/keys'; export function f(x:Missing):Missing {return x;}",
    'a/depends.ts':"export type {f} from './wrong.ts'; export const x=2;",
    'a/open.ts':"import type {X} from 'unavailable'; export function f(x:X):X{return x;}",
  }));
  const anchor='app/src/gateway/declarations/fixture/keys.d.ts';
  const values=['use','wrong','depends','open'].map(name=>({path:'a/'+name+'.ts',target:'app/src/client-modules/a/'+name+'.js',whole:false}));
  const inputs={root,sources,values,failures:new Map(),anchors:new Map([['a/keys.ts',anchor]]),
    resolve:(spec,path)=>spec==='@fixture/keys'?'a/keys.ts':spec.startsWith('.')?posix.join(posix.dirname(path),spec):undefined,
    generated:new Map([[anchor,"export declare const brand:unique symbol; export type Key=string & {[brand]:true};"]])};
  const result=clientSurfaceLinks(inputs);
  assert.deepEqual(inputs.failures.get('a/open.ts'),{owner:'a/open.ts',reason:'unresolved-import',specifier:'unavailable'});
  assert.equal(inputs.failures.get('a/depends.ts').reason,'type-check');
  assert.deepEqual(result.map(r=>r.path).sort(),['a/input.ts','a/use.ts']);
  assert.match(result.find(r=>r.path==='a/use.ts').declaration,/client-types\/a\/input\.js/);
  assert.match(result.find(r=>r.path==='a/input.ts').declaration,/gateway\/declarations\/fixture\/keys\.js/);
  const owned='app/src/client-modules/a/use.d.ts';
  inputs.generated.set(owned,'export declare const specialized: true;');
  assert.deepEqual(clientSurfaceLinks(inputs),[]);
  inputs.generated.delete(owned);
  inputs.generated.set(anchor,'export type Key=Unknown;');
  assert.deepEqual(clientSurfaceLinks(inputs),[]);
});

test('an interface augmentation belongs only to roots that import its declaration',()=>{
  const anchor='app/src/gateway/declarations/fixture/base.d.ts';
  const sources=new Map(Object.entries({
    'a/extend.ts':"import type {Base} from '@fixture/base'; declare module '@fixture/base' {interface Base {extra:string}} export type Extra=Base['extra'];",
    'a/use.ts':"import type {Extra} from './extend.ts'; export function f(x:Extra):Extra{return x;}",
    'a/unrelated.ts':"import type {Base} from '@fixture/base'; export function f(x:Base['extra']):string{return x;}",
  }));
  const roots=['use','unrelated'].map(name=>({path:'a/'+name+'.ts',target:'app/src/client-modules/a/'+name+'.js'}));
  const failures=new Map();
  const result=clientSurfaceLinks({root,sources,values:roots,anchors:new Map([['a/base.ts',anchor]]),
    resolve:(spec,path)=>spec==='@fixture/base'?'a/base.ts':posix.join(posix.dirname(path),spec),
    generated:new Map([[anchor,'export interface Base {value:number}']]),failures});
  assert.deepEqual(result.map(r=>r.path).sort(),['a/extend.ts','a/use.ts']);
  assert.match(result.find(r=>r.path==='a/extend.ts').declaration,/declare module "[^"]*fixture\/base\.js"/);
  assert.equal(failures.get('a/unrelated.ts').reason,'type-check');
});

test('alternate public paths share the original nominal type owner and default export',()=>{
  const path='a/id.ts',canonical='app/src/gateway/declarations/a/id.d.ts';
  const source='export default class ID { private value=1 }; export const key:unique symbol=Symbol();';
  const result=clientSurfaceLinks({root,sources:new Map([[path,source]]),
    values:[{path,target:'app/src/client-modules/a/id.js'}],anchors:new Map([[path,canonical]]),resolve:()=>undefined,
    generated:new Map([[canonical,'export default class ID {private value: number} export declare const key:unique symbol;']])});
  assert.equal(result.length,1);
  assert.equal(result[0].declarationOwner,canonical);
  assert.match(result[0].declaration,/export \* from "\.\.\/\.\.\/gateway\/declarations\/a\/id\.js";\nexport \{ default \} from/);
});

test('incompatible augmentations cannot both enter the published renderer',()=>{
  const anchor='app/src/gateway/declarations/fixture/base.d.ts';
  const sources=new Map(['string','number'].map(type=>['a/'+type+'.ts',
    "import type {Base} from '@fixture/base'; declare module '@fixture/base' {interface Base {extra:"+type+"}} export type Extra=Base['extra'];"]));
  const values=[...sources.keys()].map(path=>({path,target:'app/src/client-modules/'+path.replace(/\.ts$/,'.js')}));
  const failures=new Map();
  const result=clientSurfaceLinks({root,sources,values,anchors:new Map([['a/base.ts',anchor]]),resolve:()=>'a/base.ts',
    generated:new Map([[anchor,'export interface Base {value:number}']]),failures});
  assert.equal(result.length,1);
  assert.equal(failures.size,1);
});

test('strict source inference uses the actual published types for imported inferred values',()=>{
  const anchor='app/src/gateway/declarations/fixture/keys.d.ts';
  const sources=new Map(Object.entries({
    'a/ok.ts':"import {keys} from '@fixture/keys'; export const key=keys[0];",
    'a/wrong.ts':"import {keys} from '@fixture/keys'; export const key=keys.missing;",
    'a/none.ts':"import {keys} from '@fixture/absent'; export const key=keys[0];",
    'a/uses.ts':"export {key} from './ok.ts';",
  }));
  const values=[...sources.keys()].map(path=>({path,target:'app/src/client-modules/'+path.replace(/\.ts$/,'.js')}));
  const args={root,sources,values,anchors:new Map([['a/key.ts',anchor]]),generated:new Map([[anchor,
    'export declare const keys:readonly ["alpha","beta"];']]),resolve:(spec,from)=>spec==='@fixture/keys'?'a/key.ts':
      spec.startsWith('.')?posix.join(posix.dirname(from),spec):undefined};
  const rows=clientSurfaceLinks(args);
  assert.deepEqual(rows.map(r=>r.path).sort(),['a/ok.ts','a/uses.ts']);
  const ok=rows.find(r=>r.path==='a/ok.ts');
  assert.deepEqual(ok.anchoredProof.imports,[{specifier:'@fixture/keys',origin:'a/key.ts',target:anchor}]);
  assert.ok(ok.anchoredProof.files.has(anchor));
  assert.match(ok.declaration,/"alpha"/);
  args.generated.set(anchor,'export declare const keys: readonly [Unbound];');
  assert.deepEqual(clientSurfaceLinks(args),[]);
});

test('literal array declarations match the original compiler with imported types and mutable fields',async()=>{
  const ts=(await import('typescript')).default;
  const {clientDeclaration}=await import('./client-values.mjs');
  const {inferClientDeclarations}=await import('./client-inference.mjs');
  const path='scope/registry.ts';
  for (const value of ["['one','two']","[1,-2]","[true,false]","[1,'x',false]"]) {
    const raw="export const tags="+value+"; export class Group { public tags="+value+"; public limit=7; }";
    const inferred=inferClientDeclarations(new Map([[path,raw]]),[path],()=>undefined).get(path).text;
    const isolated=clientDeclaration(path,raw,{widenLiterals:true});
    const print=code=>{
      const file=ts.createSourceFile('test.d.ts',code,ts.ScriptTarget.Latest,true);
      const members=new Map();
      function walk(n) {
        if ((ts.isPropertyDeclaration(n)||ts.isVariableDeclaration(n))&&n.type) {
          const type=ts.isArrayTypeNode(n.type)?n.type.elementType:n.type;
          const base=ts.isParenthesizedTypeNode(type)?type.type:type;
          members.set(n.name.text,ts.isUnionTypeNode(base)?base.types.map(x=>x.getText()).sort():base.getText());
        }
        ts.forEachChild(n,walk);
      }
      walk(file);return members;
    };
    assert.deepEqual(print(isolated),print(inferred));
  }
  const dynamic="declare function get():number; export const tags=[get()];";
  assert.equal(clientDeclaration(path,dynamic,{widenLiterals:true}),undefined);
  const typed="export const tags=['one','two'] as const;";
  assert.equal(clientDeclaration(path,typed,{widenLiterals:true}),clientDeclaration(path,typed));
});

test('newly inferred public dependencies feed later type inference without changing module identity',async()=>{
  const {publishedClientSurfaceLinks}=await import('./client-surface-links.mjs');
  const sources=new Map(Object.entries({
    'a/leaf.ts':"export const leaf=(n:number)=>n.toString();",
    'a/middle.ts':"import {leaf} from './leaf.ts'; export const read=(n:number)=>leaf(n).trim();",
    'a/top.ts':"import {read} from './middle.ts'; export const top=(n:number)=>({value:read(n)});",
    'a/invalid.ts':"import {read} from './middle.ts'; export const bad=(n:number)=>read(n).absent;",
  }));
  const failures=new Map(),rows=publishedClientSurfaceLinks({root,sources,failures,anchors:new Map(),generated:new Map(),
    resolve:(spec,p)=>spec.startsWith('.')?posix.join(posix.dirname(p),spec):undefined,
    values:[...sources.keys()].map(path=>({path,target:'app/src/client-modules/'+path.replace(/\.ts$/,'.js')}))});
  assert.deepEqual(rows.filter(r=>r.implementation).map(r=>r.path),['a/leaf.ts','a/middle.ts','a/top.ts']);
  const top=rows.find(r=>r.path==='a/top.ts');
  assert.match(top.declaration,/value: string/);
  assert.equal(top.anchoredProof.imports[0].target,'app/src/client-modules/a/middle.d.ts');
  assert.equal(failures.get('a/invalid.ts').reason,'declaration-emit');
});

test('closed const-asserted spreads retain the full inferred literal and readonly tuple types',async()=>{
  const {clientDeclaration}=await import('./client-values.mjs');
  const ts=(await import('typescript')).default;
  const src="type Rule = Record<string,{kind:string;tags?:readonly number[]}>; const defaults={first:{kind:'one',tags:[1,2]}} as const satisfies Rule; export const both={...defaults,last:{kind:'two'}} as const satisfies Rule; export type First = typeof defaults.first;";
  const got=clientDeclaration('constants.ts',src,{widenLiterals:true});
  assert.match(got,/readonly tags: readonly \[1, 2\]/);assert.match(got,/readonly kind: "two"/);
  const path='/__port_fixture_literal.ts',options={strict:true,declaration:true,emitDeclarationOnly:true,types:[],lib:['lib.es5.d.ts']};
  const host=ts.createCompilerHost(options),base=host.getSourceFile.bind(host);
  host.getSourceFile=(p,...a)=>p===path?ts.createSourceFile(path,src,ts.ScriptTarget.Latest,true):base(p,...a);
  const program=ts.createProgram([path],options,host);
  let exact;program.emit(undefined,(_,code)=>{exact=code;});
  const compact=s=>s.replace(/\s/g,'');
  assert.equal(compact(got),compact(exact));
  const open=src.replace("tags:[1,2]","tags:calculate()");
  assert.equal(clientDeclaration('constants.ts',open,{widenLiterals:true}),undefined);
});
