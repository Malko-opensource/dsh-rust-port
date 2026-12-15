import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {posix} from 'node:path';
import ts from 'typescript';
import {namedTypeRoutes} from './named-type-routes.mjs';

function plan(entries,scopes={}){
  const sources=new Map(Object.entries(entries));
  const originalProjects=new Map([...sources].map(([p,declaration])=>[p,{declaration,project:'tsconfig.json',emptyScopeImports:scopes[p]}]));
  const resolve=(spec,path)=>{const target=posix.join(posix.dirname(path),spec);return spec.startsWith('.')&&sources.has(target)?target:undefined;};
  return namedTypeRoutes({sources,originalProjects,resolve});
}

test('an empty type import keeps only reachable ambient owners, including imports erased by the producer',()=>{
  const files={
    'base.ts':'export interface RecordType { size:number }',
    'extra.ts':'declare module "./base.ts" { interface RecordType { title:string } } export {};',
    'view.ts':'export interface Local { visible:boolean }',
    'input.ts':'import type {} from "./view.ts";import type {RecordType} from "./base.ts";export type A=RecordType["title"];',
  };
  const routed=plan(files,{'view.ts':['./extra.ts']})('input.ts',files['input.ts']);
  assert.deepEqual(routed.routes,[{specifier:'./view.ts',bindings:[],scope:['extra.ts']}]);
  assert.deepEqual(typeErrors({...files,'input.ts':routed.declaration},'input.ts'),[]);
  assert.equal(plan({...files,'view.ts':files['view.ts']+'declare global {interface Window {view:string}}'})('input.ts',files['input.ts']),undefined);
  const empty=plan({'a.ts':'import type {} from "./base.ts";','base.ts':files['base.ts']})('a.ts','import type {} from "./base.ts";');
  assert.equal(empty.declaration,'export {};');
  assert.equal(plan({'a.ts':'import "./base.ts";','base.ts':files['base.ts']})('a.ts','import "./base.ts";'),undefined);
});

function typeErrors(files,entry){
  const root='/named-declaration-test/',options={noEmit:true,strict:true,skipLibCheck:false,
    types:[],module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true};
  const host=ts.createCompilerHost(options),get=host.getSourceFile.bind(host);
  host.getSourceFile=(p,...args)=>p.startsWith(root)?files[p.slice(root.length)]&&
    ts.createSourceFile(p,files[p.slice(root.length)],options.target??ts.ScriptTarget.Latest,true):get(p,...args);
  host.resolveModuleNames=(names,from)=>names.map(s=>{
    const p=posix.join(posix.dirname(from),s);
    return p.startsWith(root)&&Object.hasOwn(files,p.slice(root.length))?{resolvedFileName:p,extension:ts.Extension.Ts}:undefined;
  });
  const program=ts.createProgram([root+entry],options,host);
  return program.getSemanticDiagnostics().map(d=>d.code);
}

test('named type reexports resolve through a star and alias to one canonical declaration',()=>{
  const files={
    'model.ts':'export declare class Token { private id; }',
    'one.ts':'export type {Token as Opaque} from "./model.ts";',
    'two.ts':'export * from "./one.ts";',
    'index.ts':'export type {Opaque as T} from "./two.ts";',
    'public.ts':'import type {T as Local} from "./index.ts"; export type {T as Public} from "./index.ts"; export interface API { value:Local }',
  };
  const result=plan(files)('public.ts',files['public.ts']);
  assert.match(result.declaration,/import type \{ Token as Local \} from "\.\/model\.ts"/);
  assert.match(result.declaration,/export type \{ Token as Public \} from "\.\/model\.ts"/);
  assert.equal(result.routes.length,2);
  assert.equal(files['public.ts'].includes('model.ts'),false);
});

test('additional declaration modules that augment the scope remain explicit even when they only occur under a discarded reexport',()=>{
  const files={
    'types.ts':'export interface Face { id:string }',
    'extension.ts':'import type {} from "./types.ts"; declare module "./types.ts" { interface Face { enabled:boolean } }',
    'nested.ts':'export type {} from "./extension.ts";',
    'index.ts':'export type {Face} from "./types.ts";export * from "./nested.ts";',
    'surface.ts':'import type {Face} from "./index.ts"; export type Flag=Face["enabled"];',
  };
  const result=plan(files)('surface.ts',files['surface.ts']);
  assert.deepEqual(result.routes[0].scope,['extension.ts']);
  assert.deepEqual(typeErrors(files,'surface.ts'),[]);
  assert.deepEqual(typeErrors({...files,'surface.ts':result.declaration},'surface.ts'),[]);
  assert.ok(typeErrors({...files,'surface.ts':result.declaration.split('\n').slice(1).join('\n')},'surface.ts').includes(2339));
  assert.match(result.declaration,/^import type \{\} from "\.\/extension\.ts";/);
  const sideEffect=files['index.ts']+'declare global { interface Window {sample:number} }';
  assert.equal(plan({...files,'index.ts':sideEffect})('surface.ts',files['surface.ts']),undefined);
});

test('namespace, star, runtime-bearing reexports, external aliases and unresolvable names retain the original entry',()=>{
  const files={'a.ts':'export declare class Thing { private name; }','barrel.ts':'export {Thing} from "./a.ts";'};
  for(const text of ['export * from "./barrel.ts";','import type * as NS from "./barrel.ts";export type X=NS.Thing;',
    'export {Thing as Public} from "./barrel.ts";','import {Thing} from "./barrel.ts";export declare class C extends Thing {}',
    'import type {Unknown} from "./barrel.ts";export interface B { x:Unknown }']){
    assert.equal(plan({...files,'entry.ts':text})('entry.ts',text),undefined);
  }
});

test('type-only transitive external imports keep their original resolution site represented in the resulting closure',()=>{
  const files={'a.ts':'export interface Value { x:1 }',
    'unrelated.ts':'import type {Plugin} from "some-peer";export type Other=Plugin;',
    'barrel.ts':'export type {Value} from "./a.ts";export type {Other} from "./unrelated.ts";',
    'use.ts':'export type {Value} from "./barrel.ts";'};
  const rerouted=plan(files)('use.ts',files['use.ts']);
  assert.deepEqual(rerouted.routes[0].scope,['unrelated.ts']);
  assert.match(rerouted.declaration,/import type \{\} from "\.\/unrelated\.ts"/);
  assert.equal(ts.createSourceFile('output.d.ts',rerouted.declaration,ts.ScriptTarget.Latest,true).parseDiagnostics.length,0);
});

test('the original compiler and target reproduce external ambient ownership using only installed declarations',async()=>{
  const {mkdtempSync,mkdirSync,writeFileSync,rmSync}=await import('node:fs');
  const {join}=await import('node:path');
  const {tmpdir}=await import('node:os');
  const {originalExternalTypeScopes,installedNamedTypeScopes,installedDeclarationModule}=await import('./named-type-scope.mjs');
  const root=mkdtempSync(join(tmpdir(),'dsh-named-scope-'));
  const options={types:[],module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,noEmit:true,noLib:true};
  const manifest='{"name":"@types/example","version":"1.0.0","types":"index.d.ts"}';
  function workspace(name){
    const dir=join(root,name),pkg=join(dir,'node_modules','@types','example');
    mkdirSync(pkg,{recursive:true});
    writeFileSync(join(pkg,'package.json'),manifest);
    writeFileSync(join(pkg,'index.d.ts'),'/// <reference path="./globals.d.ts" />\nexport interface Widget { id:string }');
    writeFileSync(join(pkg,'globals.d.ts'),'interface Window { shared:number }');
    return {dir,pkg};
  }
  try{
    const original=workspace('original'),target=workspace('target'),main=join(original.dir,'index.ts');
    const src='import type {Widget} from "example"; import "styles/missing.css"; export type Surface=Widget;';
    writeFileSync(main,src);
    const program=ts.createProgram([main],options),capture=originalExternalTypeScopes(ts,program,original.dir);
    const evidence=capture(program.getSourceFile(main),src);
    const consumer=join(original.dir,'consumer.ts'),otherPeer=join(target.dir,'lib','types','consumer.d.ts');
    writeFileSync(consumer,"import type {Surface} from './index'; export function card(props:Surface){return props;}");
    const inferredProgram=ts.createProgram([consumer],options),input=inferredProgram.getSourceFile(consumer);
    const inferred=originalExternalTypeScopes(ts,inferredProgram,original.dir);
    const inferredSurface='export declare function card(props: import("example").Widget): import("example").Widget;';
    assert.deepEqual(inferred(input,inferredSurface,join(original.dir,'lib','types','consumer.d.ts')).example,evidence.example);
    assert.equal(inferred(input,inferredSurface,otherPeer).example,undefined);
    assert.equal(inferred(input,inferredSurface).example,undefined);

    assert.deepEqual(evidence['styles/missing.css'],{target:null,effects:[]});
    assert.equal(evidence.example.effects.length,1);
    const installed=()=>installedNamedTypeScopes(ts,target.dir,ts.createCompilerHost(options),options);
    assert.equal(installed()('example',evidence.example,'app/consumer.d.ts'),'example');
    const ambient=join(original.dir,'ambient.ts'),inputText='import type {} from "example";export interface Empty {}';
    writeFileSync(ambient,inputText);
    const only=ts.createProgram([ambient],options),onlyScope=originalExternalTypeScopes(ts,only,original.dir);
    assert.deepEqual(onlyScope(only.getSourceFile(ambient),'export interface Empty {}').example,evidence.example);
    const runtimeType=(deps)=>installedDeclarationModule(ts,target.dir,ts.createCompilerHost(options),options,deps);
    const fromType=runtimeType({'@types/example':'1.0.0'});
    assert.deepEqual(fromType('example',evidence.example,'app/consumer.d.ts'),
      {specifier:'example',graph:evidence.example.graph,target:evidence.example.target});
    assert.equal(fromType('example',{...evidence.example,graph:'changed'},'app/consumer.d.ts'),undefined);
    assert.equal(runtimeType({})('example',evidence.example,'app/consumer.d.ts'),undefined);
    const {linkedTypeModule}=await import('./browser-type-module-links.mjs');
    const parse=src=>ts.createSourceFile('out.d.ts',src,ts.ScriptTarget.Latest,true).statements[0];
    const project={externalScopes:evidence};
    assert.ok(linkedTypeModule(parse('import type {} from "example";'),project,'app/model.d.ts',fromType));
    for(const text of ['export {Widget} from "example";','import "example";','import {Widget} from "example";'])
      assert.equal(linkedTypeModule(parse(text),project,'app/model.d.ts',fromType),undefined);

    const entries={
      'face.ts':'export interface Face { id:number }',
      'extra.ts':'import type {Widget} from "example";export type Unrelated=Widget;',
      'alias.ts':'export type {Face} from "./face.ts";export type {Unrelated} from "./extra.ts";',
      'page.ts':'import type {Face} from "./alias.ts"; export interface Page { selected:Face }',
    };
    const sources=new Map(Object.entries(entries)),originalProjects=new Map([...sources].map(([p,declaration])=>
      [p,{declaration,...(p==='extra.ts'&&{externalScopes:evidence})}]));
    const route=()=>namedTypeRoutes({sources,originalProjects,matchExternal:installed(),resolve:(spec,from)=>
      spec.startsWith('.')?posix.join(posix.dirname(from),spec):undefined});
    const rendered=route()('page.ts',entries['page.ts'],'app/consumer.d.ts');
    assert.match(rendered.declaration,/^\/\/\/ <reference types="example" preserve="true" \/>/);
    assert.deepEqual(rendered.routes[0].types,['example']);
    writeFileSync(join(target.pkg,'globals.d.ts'),'interface Window { shared:boolean }');
    assert.equal(installed()('example',evidence.example,'app/consumer.d.ts'),undefined);
    assert.equal(route()('page.ts',entries['page.ts'],'app/consumer.d.ts'),undefined);
  }finally{rmSync(root,{recursive:true,force:true});}
});

test('conflicting star exports and unresolved export stars cannot certify a named owner',()=>{
  const page='import type {Cell} from "./all.ts";export type View=Cell;';
  for(const stars of ['./b.ts','unavailable-package']){
    const input={'a.ts':'export interface Cell { a:1 }','b.ts':'export interface Cell { b:2 }',
      'all.ts':'export * from "./a.ts";export * from "'+stars+'";','page.ts':page};
    assert.equal(plan(input)('page.ts',page),undefined);
  }
});

test('a consumer can refer to the real emitted entry only for the same provider, declaration and output',()=>{
  const barrel='packages/a/src/index.ts',file='packages/a/src/record.ts',output='packages/a/dist/public.d.ts',consumer='packages/b/src/use.ts';
  const declarations=new Map([[barrel,'export type {State} from "./record.ts";'],[file,'export interface State { ready:boolean }'],
    [consumer,'import type {State} from "@a/lib"; export interface Use { value:State }']]);
  const records=new Map([...declarations].map(([path,declaration])=>[path,{path,declaration}]));
  const source=records.get(barrel),use=records.get(consumer);
  const digest=createHash('sha256').update(source.declaration).digest('hex');
  const resolve=(spec,from)=>spec==='@a/lib'?barrel:posix.join(posix.dirname(from),spec);
  const render=()=>namedTypeRoutes({sources:declarations,originalProjects:records,resolve})(consumer,use.declaration);
  source.emittedPaths=[output];use.externalScopes={'@a/lib':{internal:output,declarationHash:digest}};
  assert.deepEqual(render()?.routes[0].bindings.map(r=>r.owner),[file]);
  use.externalScopes['@a/lib'].declarationHash='stale';assert.equal(render(),undefined);
  use.externalScopes['@a/lib'].declarationHash=digest;
  records.get(file).emittedPaths=[output];assert.equal(render(),undefined);
  records.get(file).emittedPaths=[];source.emittedPaths=['packages/a/dist/index.d.ts'];assert.equal(render(),undefined);
});
