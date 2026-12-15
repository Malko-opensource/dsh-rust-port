import assert from 'node:assert/strict';
import test from 'node:test';
import {posix} from 'node:path';
import {compile} from 'svelte/compiler';
import {tsxProjections,projectionInputCases} from './tsx-projections.mjs';
import {projectedBarrelExports} from './tsx-projections-barrels.mjs';
import {localePropType} from './tsx-projections-locale-types.mjs';
import {slotCorePath} from './root-slots.mjs';
import {presentationTypeTarget} from './client-presentation-types.mjs';

const source=`
  const rows=[{wide:true,widths:[20,0,60]},{wide:false,widths:[40]}];
  function Bar({width}:{width?:string}){return <span style={width===undefined?undefined:{width}}/>}
  function Lines({widths}:{widths:readonly number[]}){
    return <aside>{widths.map((n,i)=>n===0?<i key={i}/>:<Bar key={i} width={n+'%'}/>)}</aside>
  }
  export function Panel(){return <div>{rows.map((r,i)=><section key={i}>{r.wide&&<Bar/>}<Lines widths={r.widths}/></section>)}</div>}
`;
test('proves literal rows across closed private calls and generates singleton data, keyed children and optional styles',()=>{
  const r=tsxProjections('Panel.tsx',source);
  assert.equal(r.whole,true,r.diagnostics.join('\n'));
  assert.deepEqual(r.components.map(c=>c.name),['Bar','Lines','Panel']);
  const code=n=>r.output.get(r.components.find(c=>c.name===n).target);
  assert.match(code('Lines'),/\{#each widths as n, i \("" \+ i\)\}/);
  assert.match(code('Bar'),/style:width/);
  assert.match(code('Panel'),/import \{ rows \} from ".\/values.js"/);
  assert.match([...r.output].find(([p])=>p.endsWith('values.js'))[1],/export const rows\s*=\s*\[/);
  for(const c of r.components)for(const generate of ['client','server'])
    assert.equal(compile(r.output.get(c.target),{filename:c.target,generate}).warnings.length,0);
});
test('excludes escaping and mutated containers, caller-owned arrays, ambiguous keys and same-type conditional rows',()=>{
  for(const changed of [
    source+'export function escape(){return rows}',
    source+'export function mutate(){rows[0].widths.push(2)}',
    source+'export function mutate(){rows.map((x,i,owner)=>owner.pop())}',
    source+`export function mutate(x){for(const r of rows){({a:r.wide}=x)}}`,
    source.replace('function Bar','export function Bar'),
    source.replace("n+'%'",'"2px;background:red"'),
    source.replace('function Lines','export function Lines'),
    source.replace('n===0?<i key={i}/>','n===0?<Bar key={i}/>'),
    source.replace('key={i}/>:<Bar key={i}','key={n}/>:<Bar key={i}'),
    source.replace('20,0,60','20,,60'),
  ]){
    const r=tsxProjections('Panel.tsx',changed);
    assert.equal(r.whole,false,changed);
  }
  const alias=tsxProjections('Rows.tsx','const data=[1,2];export { data as other };export function Rows(){return <div>{data.map(n=><b key={n}>{n}</b>)}</div>}');
  assert.equal(alias.components.length,0);
  const collisions=tsxProjections('Rows.tsx','const data=[1,"1"];export function Rows(){return <div>{data.map(n=><b key={n}>{n}</b>)}</div>}');
  assert.equal(collisions.components.length,0);
});
test('keeps deferred native observer helpers and their actual children declarations in complete typed facades',()=>{
  const src=`import {type ReactNode} from 'react';
    export function Frame({children}:{children?:ReactNode}){return <section>{children}</section>}
    export function observe(element:HTMLElement):()=>void{
      const observer=new ResizeObserver(()=>element.toggleAttribute("data-observed"));
      observer.observe(element);return ()=>observer.disconnect()
    }`;
  const opts={reactNodeTypes:presentationTypeTarget};
  const r=tsxProjections('Frame.tsx',src,opts);
  assert.equal(r.whole,true,r.diagnostics.join('\n'));
  assert.deepEqual(r.values.map(v=>[v.name,v.callOnly]),[['observe',true]]);
  const decl=[...r.output].find(([p])=>p.endsWith('/index.d.ts'))[1];
  assert.match(decl,/import type \{ ReactNode \} from ".*presentation-types.js"/);
  assert.match(decl,/export declare function observe\(element: HTMLElement\): \(\) => void/);
  const inputs=projectionInputCases('Frame.tsx',src,['Frame'],r.fixtureTypes);
  assert.match(inputs,/"children"\]: "child text"/);assert.match(inputs,/"children"\]: 0/);
  for(const replacement of [src+'const eager=new ResizeObserver(()=>{});',
    src.replace('return <section>{children}</section>','return <section>{observe(document.body)}</section>'),
    src.replace('new ResizeObserver','new UnregisteredObserver')]){
    assert.equal(tsxProjections('Frame.tsx',replacement,opts).whole,false);
  }
});
test('matches both the actual source and emitted locale registration and shares its canonical type module',()=>{
  const origin='pkg/locale.ts',target='app/src/labels/locale.d.ts',base=posix.join('app/src/ported',posix.dirname(slotCorePath),'locale-types.d.ts');
  const relative=posix.relative(posix.dirname(target),base).replace(/\.d\.ts$/,'.js');
  function entry(module,ns){return `export const NS="labels";
    declare module "${module}" {interface LocaleNamespaceMap{"${ns}":"on"|"off"}}
    export type Translator=import("${module}").TranslateNS<typeof NS>`;}
  const state={sources:new Map([[origin,entry('slots','labels')]]),localeTypes:new Map([[origin,target]]),
    output:new Map([[target,entry(relative,'labels')],[base,'export type TranslateNS<N>=(key:N)=>string']]),
    resolvePath:(_p,s)=>s==='slots'?slotCorePath:undefined};
  const resolve=()=>localePropType(origin,'Translator',state);
  assert.deepEqual([...resolve().bytes.files.keys()],[target,base]);
  for(const changed of [entry(relative,'other'),entry(relative,'labels').replace('<typeof NS>',''),
    entry('slots','labels'),entry('./missing.js','labels')]){
    state.output.set(target,changed);assert.equal(resolve(),undefined);
  }
  state.output.set(target,entry(relative,'labels'));
  state.sources.set(origin,entry('other','labels'));assert.equal(resolve(),undefined);
});
test('joins real complete values and types into an existing named public facade and retains verified aliases',()=>{
  const path='pkg/index.ts',target='app/src/browser/index.ts',view='pkg/Cell.tsx';
  const r=tsxProjections(view,'export interface CellProps{value:string} export function Cell({value}:CellProps){return <i>{value}</i>}');
  assert.equal(r.whole,true,r.diagnostics.join('\n'));
  const original="export {First} from './First.ts';export {Cell as Item, type CellProps as ItemProps, absent} from './Cell.tsx';export {Last} from './Last.ts';";
  const current="export { First } from './first.js';\nexport { Last } from './last.js';\n";
  const opts={path,target,original,current,resolvePath:(p,s)=>posix.join(posix.dirname(p),s),output:r.output,
    rows:[{path:view,whole:true,targets:[...r.output.keys()]}]};
  const joined=projectedBarrelExports(opts);
  assert.deepEqual(joined.exports.map(v=>[v.local,v.name,!!v.typeOnly]),[['Cell','Item',false],['CellProps','ItemProps',true]]);
  assert.match(joined.code,/First[^\n]*\nexport \{ Cell as Item, type CellProps as ItemProps \}[^\n]*\nexport \{ Last/);
  assert.equal(projectedBarrelExports({...opts,current:joined.code}).code,joined.code);
  assert.equal(projectedBarrelExports({...opts,rows:[]}).code,current);
  assert.equal(projectedBarrelExports({...opts,current:"export * from './other.js'"}).exports.length,0);
});
