import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {dirname,posix,resolve} from 'node:path';
import test from 'node:test';
import ts from 'typescript';
import {compile} from 'svelte/compiler';
import {projectViewGraph} from './tsx-projections-graph.mjs';
import {projectionInputCases} from './tsx-projections.mjs';
import {slotCorePath} from './root-slots.mjs';

const root=fileURLToPath(new URL('..',import.meta.url)),read=path=>readFileSync(resolve(root,path),'utf8');
const origin=read('upstream/adapters/'+slotCorePath),target='app/src/client-modules/'+slotCorePath.replace(/\.ts$/,'.d.ts'),published=read(target);
const view='pkg/src/View.tsx',reg='pkg/src/register.ts',outlet='app/src/ForwardSlot.svelte';
const fixture=`import {memo} from 'react';import type {PropsRenderSlots as Children} from 'slots';
  export const View=memo(function View({renderSlot}:Pick<Children<'queued.item'>,'renderSlot'>){
    return <aside>{renderSlot('queued.item',{})}</aside>;
  });`;
const registration=`import type {} from 'slots';declare module 'slots' {interface SlotMap{'queued.item':{kind:'single';scope:'root'}}}`;
function project({source=fixture,augmentation=registration,publishedType=published,core=origin,unrelated=false,consumer}={}){
  const files=new Map([[view,source],[reg,augmentation],[slotCorePath,core]]);
  const pending=new Map([[view,source]]);
  if(consumer){const f='pkg/src/Use.tsx';files.set(f,consumer);pending.set(f,consumer);}
  if(unrelated){
    const other='elsewhere/Panel.tsx';files.set(other,registration+';export function Panel(){return <b/>}');pending.set(other,files.get(other));files.set(reg,'export {};');
  }
  return projectViewGraph(pending,{sources:files,output:new Map(),
    resolvePath:(_p,s)=>s==='slots'?slotCorePath:s==='pkg/client'?reg:s==='./View.tsx'?view:undefined,
    packages:new Map([['pkg',{root:'pkg',exports:{'./client':'./src/register.ts'}}]]),
    staticComponents:new Map([[outlet,'<slot/>']]),slotOutlets:{ordinary:outlet},
    projectedSlotTypes:new Map([[slotCorePath,{target,declaration:publishedType}]])}).get(view);
}

test('a selected checked slot member augments the canonical dispatcher and preserves a memoized component input',()=>{
  const r=project();assert.equal(r.whole,true,r.diagnostics.join('\n'));
  const c=r.components[0],entry=posix.dirname(c.target)+'/index.d.ts',declaration=r.output.get(entry);
  assert.match(declaration,/Pick<PropsRenderSlots<"queued.item">, "renderSlot">/);
  assert.match(declaration,/declare module ".*ui-slots\/src\/client\/index\.js"/);
  assert.deepEqual(r.contracts.get('View').props,['renderSlot']);
  assert.equal(compile(r.output.get(c.target),{filename:c.target,generate:'client'}).warnings.length,0);
  const cases=projectionInputCases(view,fixture,['View'],r.fixtureTypes);
  assert.match(cases,/dsh\.test\.slot-input/);
  // Use the installed Svelte declarations and the actual canonical slot core.
  // Unknown slot names and a React-style null result must fail type-checking.
  const file=resolve(root,'tools/tsx-projection-slot-contract.ts').replaceAll('\\','/');
  const surface=resolve(root,entry).replaceAll('\\','/');
  const use=`import type {ComponentProps} from 'svelte'; import {View} from '../${entry.replace(/\.d\.ts$/,'.js')}';
    declare const props:ComponentProps<typeof View>; const narrowed:'queued.item'=props.renderSlot('queued.item',{}).slotKey;
    // @ts-expect-error original slot key domain
    props.renderSlot('wrong',{});
    // @ts-expect-error must produce the native renderer request
    const invalid:typeof props={renderSlot:()=>null};`;
  const virtual=new Map([[file,use],[surface,declaration]]),dirs=new Set();
  for(const key of virtual.keys())for(let d=dirname(key);d!==dirname(d);d=dirname(d))dirs.add(d.replaceAll('\\','/'));
  const opts={target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,
    strict:true,noEmit:true,skipLibCheck:false,types:[],allowImportingTsExtensions:true};
  const host=ts.createCompilerHost(opts),get=host.getSourceFile.bind(host),exists=host.fileExists.bind(host),directory=host.directoryExists.bind(host);
  host.fileExists=p=>virtual.has(p)||exists(p);host.directoryExists=p=>dirs.has(p)||directory(p);
  host.getSourceFile=(p,...args)=>virtual.has(p)?ts.createSourceFile(p,virtual.get(p),opts.target,true):get(p,...args);
  const program=ts.createProgram([file,surface],opts,host);
  const errors=[...virtual.keys()].flatMap(p=>program.getSemanticDiagnostics(program.getSourceFile(p)));
  assert.equal(errors.map(d=>ts.flattenDiagnosticMessageText(d.messageText,' ')).join('\n'),'');
});
test('unlinked or changed augmentations, additional props or types and incompatible renderer returns remain partial',()=>{
  for(const opts of [
    {unrelated:true},
    {consumer:"import {View as V} from './View.tsx';export const originalInner=V.type;"},
    {consumer:"import {View as V} from './View.tsx';export {V as Raw};"},
    {consumer:"export function load(){return import('./View.tsx')}"},
    {consumer:"export {View as Raw} from './View.tsx';"},
    {augmentation:registration.replace("'queued.item'","'missing'")},
    {augmentation:registration.replace("scope:'root'","scope:'root';inject:{extra:string}")},
    {augmentation:registration.replace("kind:'single'","kind:'hoc'")},
    {augmentation:registration.replace("module 'slots'","module 'other'")},
    {source:fixture.replace("'renderSlot'>","'renderSlot'|'__renders'>")},
    {source:fixture+'export type Extra=string;'},
    {source:fixture.replace('import type {PropsRenderSlots','type Pick<A,B>={renderSlot:(s:string,p:object)=>null}; import type {PropsRenderSlots')},
    {publishedType:published.replace('slotKey: typeof key','slotKey: number')},
  ]){
    const r=project(opts);assert.equal(r.whole,false,JSON.stringify(Object.keys(opts)));
  }
});
