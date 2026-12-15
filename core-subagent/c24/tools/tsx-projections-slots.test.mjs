import assert from 'node:assert/strict';
import test from 'node:test';
import {posix} from 'node:path';
import {compile} from 'svelte/compiler';
import {slotCorePath} from './root-slots.mjs';
import {projectViewGraph} from './tsx-projections-graph.mjs';

const contract=`
  import type {ReactNode} from 'react';
  type RenderSlotFn<K extends string>=(key:K,owner:object,opts?:object)=>ReactNode;
  export type PropsRenderSlots<K extends string>={renderSlot:RenderSlotFn<K>;
    renderSlotChain:(key:K,owner:object,opts?:object)=>ReactNode};
  type RenderFactorySlot=(name:string,props:object,options?:object)=>ReactNode;
  export interface PropsRenderFactories {renderFactorySlot:RenderFactorySlot}
  export interface SessionStandardProps {}
`;
const store='packages/client/store/src/client/contract.ts';
const selector='export type SnapshotSelectorHook<T> = <S>(sel:(value:T)=>S,eq?:(a:S,b:S)=>boolean)=>S;';
const ordinary='app/src/ForwardSlot.svelte',factory='app/src/FactoryOutlet.svelte';
const outlets={ordinary,factory};
function graph(entries,extra={}){
  const types='export type {PropsRenderSlots as Children,PropsRenderFactories as Factory} from "slot-api";';
  const sources=new Map([[slotCorePath,contract],[store,selector],['shared.ts',types],...entries]);
  return projectViewGraph(new Map(entries),{sources,output:new Map(),slotOutlets:outlets,
    staticComponents:new Map([[ordinary,'<b/>'],[factory,'<b/>']]),
    resolvePath:(p,s)=>s==='slot-api'?slotCorePath:s==='store-api'?store:s.startsWith('.')?posix.join(posix.dirname(p),s):undefined,...extra});
}

test('resolved host call signatures lower to their ordinary, chain and factory outlets through aliases; callers link to the generated body',()=>{
  const source=`
    import type {Children,Factory} from './shared.ts';
    type Render=Pick<Children<'panel'>,'renderSlot'>;
    export function Panel({renderSlot:send}:Render){return send('panel',{})}
    export function Chained(props:Children<'history'>){return props.renderSlotChain('history',{}, {only:'row'})}
    export function Item({renderFactorySlot:make}:Factory){return <div>{make('details',{index:2})}</div>}
  `;
  const consumer=`import {Panel as Body} from './leaf.tsx';
    import type {Children} from './shared.ts';
    export function Outer({renderSlot}:Children<'panel'>){return <Body renderSlot={renderSlot}/>}`;
  const r=graph([['outer.tsx',consumer],['leaf.tsx',source]]);
  const leaf=r.get('leaf.tsx'),outer=r.get('outer.tsx');
  assert.deepEqual(leaf.components.map(v=>[v.name,v.links]),[['Panel',[ordinary]],['Chained',[ordinary]],['Item',[factory]]]);
  assert.deepEqual(outer.components[0].links,[leaf.components[0].target]);
  assert.equal(leaf.whole,false);
  for(const c of leaf.components){
    const code=leaf.output.get(c.target);assert.match(code,/request=\{/);
    for(const generate of ['server','client'])compile(code,{filename:c.target,generate});
  }
});

test('a similarly named callback, shadowed dispatcher, wrong keys, custom memo comparers and JSX options retain their diagnostics',()=>{
  const base="import type {Children} from './shared.ts';";
  const programs=[
    base+"export function Wrong({renderSlot}:{renderSlot:(key:'panel',owner:object)=>string}){return <div>{renderSlot('panel',{})}</div>}",
    base+"export function Wrong({renderSlot}:Children<'other'>){return renderSlot('panel',{})}",
    base+"export function Wrong({renderSlot}:Children<'panel'>){return renderSlot('panel',{}, {fallback:<i/>})}",
    base+"export function Wrong({renderSlot}:Children<'panel'>){const other=renderSlot;return <div>{other('panel',{})}</div>}",
    base+"import {memo} from 'react';export const Wrong=memo(function Wrong({renderSlot}:Children<'panel'>){return renderSlot('panel',{})},()=>true);",
    base+"import {memo} from 'custom';export const Wrong=memo(function Wrong({renderSlot}:Children<'panel'>){return renderSlot('panel',{})});",
    base+"import {memo} from 'react';export const Wrong=memo(function Wrong({renderSlot}:Children<'panel'>){return <div>{Date.now()}{renderSlot('panel',{})}</div>});",
    base+"export function Wrong({renderSlot}:Children<'panel'>){return [1].map(renderSlot=><div>{renderSlot('panel',{})}</div>)}",
  ];
  const entries=programs.map((s,i)=>['invalid'+i+'.tsx',s]);
  for(const [path,r] of graph(entries))assert.equal(r.components.length,0,path);
});

test('a verified default memo forwarder preserves its source seat and unsupported public types stay partial',()=>{
  const source=`import {memo as remember} from 'react';import type {Children} from './shared.ts';
    export const Panel=remember(function Panel({renderSlot:choose}:Children<'panel'>){return <div aria-hidden>{choose('panel',{})}</div>});`;
  const entries=[['partial.tsx',source]];
  const good=graph(entries).get('partial.tsx');
  assert.equal(good.components.length,1,good.diagnostics.join('\n'));assert.equal(good.whole,false);
  assert.match(good.output.get(good.components[0].target),/request=\{choose\(/);
  assert.equal(graph(entries,{staticComponents:new Map()}).get('partial.tsx').components.length,0);
});

test('a factory receives its proven local component type and selects real source snapshots eagerly in statement order',()=>{
  const tree=`
    import type {SnapshotSelectorHook as Read} from 'store-api';import type {Factory,Children} from './shared.ts';
    function Inner({renderSlot}:Children<'panel'>){return renderSlot('panel',{})}
    import type {SessionStandardProps as Session} from 'slot-api';
    declare module 'slot-api' { interface SessionStandardProps {useLeft:Read<{visible:boolean}>;useRight:Read<{label:string}>} }
    type Live=Factory & Session;
    export function Parent({useLeft:readLeft,useRight,renderFactorySlot}:Live){
      const visible=readLeft(s=>s.visible);const label=useRight(s=>s.label);
      return renderFactorySlot('frame',{value:visible ? label : ''},{slots:{body:Inner}});
    }`;
  const path='Runtime.tsx';
  const r=graph([[path,tree]]).get(path);
  const caller=r.components.find(c=>c.name==='Parent'),inner=r.components.find(c=>c.name==='Inner');
  assert.ok(caller,r.diagnostics.join('\n'));
  assert.deepEqual(caller.links,[inner.target,factory]);
  const code=r.output.get(caller.target);
  assert.match(code,/\$derived\.by\(/);
  assert.ok(code.indexOf('const visible = readLeft')<code.indexOf('const label = useRight'));
  assert.match(code,/slots:\s*\{\s*body:\s*Inner/);
  assert.match(code,/Missing getServerSnapshot/);
  for(const generate of ['server','client'])assert.equal(compile(code,{filename:caller.target,generate}).warnings.length,0);
  for(const src of [
    tree.replace("import type {SnapshotSelectorHook as Read} from 'store-api';","type Read<T>=<S>(fn:(s:T)=>S)=>S;"),
    tree.replace('type Live=Factory & Session;', 'type Live=Factory & {useLeft:Read<{visible:boolean}>;useRight:Read<{label:string}>};'),
    tree.replace('readLeft(s=>s.visible)','readLeft(s=>track(s))'),
    tree.replace('body:Inner','body:unknownComponent'),tree.replace('body:Inner','body:()=>null'),
    tree.replace("{slots:{body:Inner}}","{fallback:Inner}"),
  ])assert.ok(!graph([[path,src]]).get(path).components.some(c=>c.name==='Parent'));
});
