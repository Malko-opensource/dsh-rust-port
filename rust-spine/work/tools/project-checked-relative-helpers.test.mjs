import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import ts from 'typescript';
import {posix,join,dirname} from 'node:path';
import test from 'node:test';
import {root} from './convert.mjs';
import {referenceBytes} from './reference-values.mjs';
import {projectCheckedRelativeHelpers,verifyProjectCheckedHelpers} from './project-checked-relative-helpers.mjs';
import {publishedClientSurfaceLinks} from './client-surface-links.mjs';

const blob=raw=>createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex');
const project='packages/client/sample/tsconfig.client.json',configBlob='a'.repeat(40);
const dir='packages/client/sample/src/client/',leaf=dir+'leaf.ts',caller=dir+'caller.ts';
async function generate(modules,{blocked=new Set(),brokenProject=false,owners=new Map(),generated=new Map()}={}){
  const sources=new Map([...modules].map(([path,code])=>[path,Buffer.from(code)]));
  const projects=new Map([...sources].map(([path,raw])=>[path,{path,project,configBlob,
    sourceBlob:blob(raw),declaration:'export declare const fixture: unknown;'}]));
  return projectCheckedRelativeHelpers({root,paths:sources.keys(),sources,projects,
    successfulProjects:[{path:project,gitBlob:brokenProject?'0'.repeat(40):configBlob}],
    owners,generated,blocked,resolve:(s,p)=>posix.join(posix.dirname(p),s)});
}
test('verified relative helper values share one ESM owner through reexports and cycles',async()=>{
  const modules=new Map([[leaf,"import {label} from './caller.ts'; export const lookup={process:3}; export function name(){return label}"],
    [caller,"export {lookup as counts} from './leaf.ts'; export const label='kept';"]]);
  const {rows,failures}=await generate(modules);
  assert.equal(failures.size,0);assert.equal(rows.length,2);
  assert.equal(rows[0].links['./caller.ts'],'./caller.js');
  assert.match(rows[1].js,/export \{ lookup as counts \} from "\.\/leaf\.js"/);
  assert.deepEqual(rows[1].dependencies,[[leaf,'app/src/client-modules/'+leaf.replace(/\.ts$/,'.js')]]);
});
test('missing exports, configuration drift, runtime globals and competing owners stay pending',async()=>{
  const modules=new Map([[leaf,'export const key=1;'],[caller,"export {absent} from './leaf.ts';"]]);
  assert.deepEqual((await generate(modules)).rows.map(r=>r.path),[leaf]);
  assert.equal((await generate(modules,{brokenProject:true})).rows.length,0);
  assert.equal((await generate(modules,{blocked:new Set([leaf])})).rows.length,0);
  for(const code of ['export const x=process.env;', 'export const x={process};','export const x=globalThis.process;',
    "export const f=()=>import('./leaf.ts')","export {useState} from 'react';"]){
    const {rows}=await generate(new Map([[caller,code]]));assert.equal(rows.length,0,code);
  }
  const target='app/src/ported/previous-owner.js';
  const {rows}=await generate(new Map([[leaf,'export const key=1;'],[caller,"export {key} from './leaf.ts';"]]),
    {owners:new Map([[leaf,target]]),generated:new Map([[target,'export const key=1;']])});
  assert.deepEqual(rows.map(r=>r.path),[caller]);assert.equal(rows[0].dependencies[0][1],target);
});

test('the pinned chat group-tree data property emits a callable named JS export',async()=>{
  const path='packages/client/ui-chat/src/client/contract/group-tree.ts';
  const manifest=JSON.parse(readFileSync(root+'/upstream/translated.json','utf8'));
  const owner=manifest.browserTypes.find(r=>r.path===path);
  const raw=referenceBytes(owner);
  const {rows}=await generate(new Map([[path,raw.toString()]]));
  assert.equal(rows.length,1);
  const module=ts.createSourceFile(path+'.js',rows[0].js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const fn=module.statements.find(ts.isFunctionDeclaration);
  assert.equal(fn.name.text,'isAtOrOutside');
  assert.ok(fn.modifiers.some(m=>m.kind===ts.SyntaxKind.ExportKeyword));
  const table=module.statements.find(ts.isVariableStatement).declarationList.declarations[0].initializer;
  assert.ok(table.properties.some(p=>ts.isPropertyAssignment(p)&&p.name.text==='process'&&p.initializer.text==='3'));
});

test('deferred helpers use original project declarations without invalidating established augmentations',()=>{
  const anchor='app/src/gateway/declarations/fixture/base.d.ts';
  const ordinary=t=>"import type {Base} from '@fixture/base'; declare module '@fixture/base' {interface Base {extra:"+t+"}} export type Extra=Base['extra'];";
  const earlier='a/current.ts',later='a/incompatible.ts',safe='a/function.ts';
  const raw="export function lower(value:string) {return value.toLowerCase();}";
  const declaration="export declare function lower(value: string): string;";
  const sources=new Map([[earlier,ordinary('string')],[later,ordinary('number')],[safe,raw]]);
  const output=path=>({path,target:'app/src/client-modules/'+path.replace(/\.ts$/,'.js')});
  const failures=new Map();
  const rows=publishedClientSurfaceLinks({root,sources,values:[output(earlier)],deferredValues:[output(later),output(safe)],
    originalProjects:new Map([[safe,{path:safe,declaration}],[later,{path:later,declaration:ordinary('number')}]]),
    anchors:new Map([['a/base.ts',anchor]]),resolve:spec=>spec==='@fixture/base'?'a/base.ts':undefined,
    generated:new Map([[anchor,'export interface Base {value:number}']]),failures});
  assert.ok(rows.some(r=>r.implementation&&r.path===earlier));
  assert.ok(!rows.some(r=>r.implementation&&r.path===later));
  const added=rows.find(r=>r.path===safe&&r.implementation);
  assert.equal(added.originalProject.declaration,declaration);
  assert.ok(failures.has(later));
});

test('publication replay rejects changed relative owners and unsupported completeness',async()=>{
  const base='packages/client/ui-chat/src/client/',a=base+'a.ts',b=base+'b.ts';
  const sources=new Map([[a,Buffer.from('export const value=1;')],[b,Buffer.from("export {value} from './a.ts';")]]);
  const projects=new Map([...sources].map(([path,raw])=>[path,{path,project,configBlob,sourceBlob:blob(raw),declaration:'export declare const value=1;'}]));
  const successfulProjects=[{path:project,gitBlob:configBlob}];
  const temp=mkdtempSync(join(tmpdir(),'project-checked-helpers-'));
  try{
    const {rows}=await projectCheckedRelativeHelpers({root:temp,paths:sources.keys(),sources,projects,successfulProjects,
      owners:new Map(),generated:new Map(),resolve:(spec,from)=>posix.join(posix.dirname(from),spec)});
    const manifest={adapted:[],browserSourceInputs:[],browserValues:[],projectCheckedHelpers:[],originalProjectBuild:{projects:successfulProjects}};
    const tracked=[],publishedOwners=new Map();
    for(const {js,links,...proof} of rows){
      mkdirSync(dirname(join(temp,proof.target)),{recursive:true});writeFileSync(join(temp,proof.target),js);
      manifest.projectCheckedHelpers.push({...proof,firstFailure:{reason:'type-check',diagnostic:2339}});
      manifest.browserValues.push({path:proof.path,target:proof.target,gitBlob:proof.gitBlob,links,whole:false,
        runtimeLinks:{runtime:true,bindings:[],external:[],dependencies:proof.dependencies.map(([dep])=>dep),projectChecked:true}});
      tracked.push({path:proof.path,blob:proof.gitBlob,status:'client-values-emitted',targets:[proof.target]});
      publishedOwners.set(proof.path,proof.target);
    }
    const replay=()=>verifyProjectCheckedHelpers(temp,manifest,projects,publishedOwners,r=>sources.get(r.path),tracked);
    assert.deepEqual(await replay(),{implementations:2,whole:0,partial:2});
    manifest.browserValues[0].whole=true;await assert.rejects(replay,/Missing checked public declaration/);
    manifest.browserValues[0].whole=false;manifest.projectCheckedHelpers[1].dependencies[0][0]='alternate.ts';
    await assert.rejects(replay,/evidence differs/);
  }finally{rmSync(temp,{recursive:true,force:true});}
});

test('helper replay resolves published imports through a pre-existing owner and rejects a broken transitive export',async()=>{
  const base='packages/client/ui-chat/src/client/',helper=base+'consumer.ts',provider=base+'provider.ts';
  const old='app/src/ported/provider.js',deep='app/src/ported/deep.js';
  const input=Buffer.from("export {value} from './provider.ts';"),sources=new Map([[helper,input]]);
  const projects=new Map([[helper,{path:helper,project,configBlob,sourceBlob:blob(input),declaration:'export declare const value: number;'}]]);
  const successfulProjects=[{path:project,gitBlob:configBlob}],temp=mkdtempSync(join(tmpdir(),'checked-helper-closure-'));
  try{
    const generated=new Map([[old,"export {original as value} from './deep.js';"],[deep,'export const original=1;']]);
    const owners=new Map([[provider,old]]);
    const {rows}=await projectCheckedRelativeHelpers({root:temp,paths:sources.keys(),sources,projects,successfulProjects,
      owners,generated,resolve:(spec,from)=>posix.join(posix.dirname(from),spec)});
    assert.equal(rows.length,1);
    const [{js,links,...proof}]=rows;
    generated.set(proof.target,js);
    for(const [target,bytes] of generated){mkdirSync(dirname(join(temp,target)),{recursive:true});writeFileSync(join(temp,target),bytes);}
    const value={path:helper,target:proof.target,gitBlob:proof.gitBlob,links,whole:false,
      runtimeLinks:{runtime:true,bindings:[],external:[],dependencies:[provider],projectChecked:true}};
    const manifest={adapted:[{path:provider,targets:[old,deep]}],browserSourceInputs:[],browserValues:[value],
      projectCheckedHelpers:[{...proof,firstFailure:{reason:'missing-dependency',dependency:provider}}],originalProjectBuild:{projects:successfulProjects}};
    const published=new Map([...owners,[helper,proof.target]]);
    const tracked=[{path:helper,blob:proof.gitBlob,status:'client-values-emitted',targets:[proof.target]}];
    const verify=()=>verifyProjectCheckedHelpers(temp,manifest,projects,published,r=>sources.get(r.path),tracked);
    assert.deepEqual(await verify(),{implementations:1,whole:0,partial:1});
    writeFileSync(join(temp,deep),'export const replacement=1;');
    await assert.rejects(verify,/Unresolved project-checked helpers/);
  }finally{rmSync(temp,{recursive:true,force:true});}
});

test('workspace export resolution requires the importer, build entry and matching packaged implementation',async()=>{
  const {projectHelperPackageResolver}=await import('./project-helper-packages.mjs');
  const {projectHelperGroups}=await import('./project-checked-relative-helpers.mjs');
  const consumer='packages/client/ui-chat/src/client/sample.ts',provider='packages/shared/format/src/display.ts';
  const spec='@sample/format/display',target='app/src/ported/display.js';
  const cfg='tsconfig.base.json',imp='packages/client/ui-chat/package.json',pkg='packages/shared/format/package.json',config='packages/shared/format/tsconfig.json';
  const descriptors=new Map([[cfg,{compilerOptions:{module:'esnext',declaration:true,paths:{[spec]:['./'+provider]}}}],
    [imp,{dependencies:{'@sample/format':'workspace:*'}}],[pkg,{name:'@sample/format',type:'module',exports:{'./display':{types:'./lib/types/display.d.ts',default:'./lib/types/display.js'}}}],
    [config,{extends:'../../../tsconfig.base.json',compilerOptions:{rootDir:'src',outDir:'lib/types'},include:['src']}]]);
  const raw=Buffer.from("export { format as pretty } from '@sample/format/display';");
  async function run(change,output='export const format = String;'){
    const manifests=structuredClone(descriptors);change?.(manifests);
    const inputs=new Map([...manifests].map(([p,j])=>[p,Buffer.from(JSON.stringify(j))]));
    const tracked=new Map([...inputs].map(([p,b])=>[p,{blob:blob(b)}]));tracked.set(provider,{});tracked.set(consumer,{});
    const packageOwner=projectHelperPackageResolver({tracked,inputs,sources:tracked});
    return projectCheckedRelativeHelpers({root,paths:[consumer],sources:new Map([[consumer,raw]]),
      projects:new Map([[consumer,{path:consumer,project,configBlob,sourceBlob:blob(raw),declaration:'export { format as pretty } from "@sample/format/display";'}]]),
      successfulProjects:[{path:project,gitBlob:configBlob}],owners:new Map([[provider,target]]),generated:new Map([[target,output]]),
      resolve:()=>provider,packageOwner});
  }
  const {rows}=await run();
  assert.deepEqual(rows[0].packages,[{specifier:spec,path:provider,inputs:[cfg,imp,pkg,config].sort()}]);
  assert.match(rows[0].js,/export \{ format as pretty \} from "[.][.]/);
  const previous='packages/client/ui-chat/src/client/relative.ts';
  const groups=projectHelperGroups([{path:previous,dependencies:[]},...rows],()=>({reason:'type-check'}));
  assert.deepEqual(groups.map(g=>g.map(r=>r.path)),[[previous],[consumer]]);
  for(const mutate of [m=>delete m.get(imp).dependencies,m=>m.get(pkg).exports['./display'].browser='./other.js',
    m=>m.get(config).compilerOptions.noEmit=true,m=>m.get(cfg).compilerOptions.paths[spec]=['./other.ts']]){
    assert.equal((await run(mutate)).rows.length,0);
  }
  assert.equal((await run(null,'export const changed=String;')).rows.length,0);
});

test('external helper imports preserve the bare ESM specifier only with a matching package pin',async()=>{
  const m=JSON.parse(readFileSync(join(root,'upstream/translated.json')));
  const {browserLibraries}=await import('./browser-libraries.mjs');
  const libraries=browserLibraries(referenceBytes(m.browserLibraryLock).toString(),JSON.parse(readFileSync(join(root,'package-lock.json'))).packages);
  const consumer='packages/client/ui-primitives/src/client/format.ts',raw=Buffer.from("export { clsx as format } from 'clsx';");
  const options={root,paths:[consumer],sources:new Map([[consumer,raw]]),projects:new Map([[consumer,{path:consumer,project,configBlob,
    sourceBlob:blob(raw),declaration:'export {clsx as format} from "clsx";'}]]),successfulProjects:[{path:project,gitBlob:configBlob}],
    owners:new Map(),generated:new Map(),resolve:()=>undefined};
  const {rows}=await projectCheckedRelativeHelpers({...options,libraries});
  assert.equal(rows.length,1);assert.deepEqual(rows[0].external,[libraries.pin('clsx',consumer)]);
  assert.equal(Object.keys(rows[0].links).length,0);assert.match(rows[0].js,/from 'clsx'/);
  assert.equal((await projectCheckedRelativeHelpers(options)).rows.length,0);
});
