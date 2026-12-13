import assert from 'node:assert/strict';
import {posix} from 'node:path';
import test from 'node:test';
import {compile} from 'svelte/compiler';
import {slotCorePath} from './root-slots.mjs';
import {projectViewGraph} from './tsx-projections-graph.mjs';

// The compiler must follow the plugin's public entry to load this augmentation.
// The renderer module itself imports neither the registration nor its dictionary.
const contract=`
  export interface LocaleNamespaceMap {}
  export type Translate<K extends string=string>=(key:K,params?:Record<string,unknown>)=>string;
  export type PropsLocale<N>=N extends keyof LocaleNamespaceMap?{t:Translate<LocaleNamespaceMap[N]&string>}:object;
`;
const path='packages/one/src/Label.tsx';
const body=`
  import type {PropsLocale as Localized} from 'slots';
  import type {Info} from './record.ts';
  export function Label({t:copy,info,reverse}:Localized<'sample'>&{info:Info;reverse:boolean}) {
    return <span role="status" title={copy('name')}>{copy(reverse?'next':'current',{count:info.count})} {info.name}</span>;
  }
`;
function project(src,record='export interface Info { count:number; name:string }',registered=true){
  const files=new Map([[slotCorePath,contract],[path,src],['packages/one/src/record.ts',record],
    ['packages/one/src/register.ts',registered?`import type {} from 'slots';declare module 'slots'{
      interface LocaleNamespaceMap{sample:'name'|'next'|'current'}
    }`:'export {};']]);
  return projectViewGraph(new Map([[path,src]]),{sources:files,output:new Map(),slotOutlets:{},
    packages:new Map([['owner',{root:'packages/one',exports:{'./client':'./src/register.ts'}}]]),
    resolvePath:(p,s)=>s==='slots'?slotCorePath:s==='owner/client'?'packages/one/src/register.ts':
      s.startsWith('.')?posix.join(posix.dirname(p),s):undefined}).get(path);
}

test('locale keys follow the original package registration and interpolation accepts only primitive data',()=>{
  const r=project(body);
  assert.equal(r.components.length,1,r.diagnostics.join('\n'));
  assert.equal(r.whole,false);
  const c=r.components[0],code=r.output.get(c.target);
  assert.match(code,/copy\(reverse\s*\?/);
  for(const generate of ['client','server'])assert.equal(compile(code,{filename:c.target,generate}).warnings.length,0);
  for(const [source,record,registered] of [
    [body,undefined,false],
    [body.replace("copy('name')","copy('unknown')")],
    [body.replace("Localized<'sample'>","{t:(key:string,params?:object)=>string}")],
    [body.replace('{count:info.count}','{...info}')],
    [body,'export interface Info {count:object;name:string}'],
    [body,'export interface Info {get count():number;name:string}'],
    [body.replace('{count:info.count}',"{count:{toString(){return 'once'}}}")],
    [body.replace("copy('name')","(() => { const copy = () => 'x'; return copy() })()")],
  ]){
    const rejected=project(source,record,registered);
    assert.equal(rejected.components.length,0,rejected.diagnostics.join('\n'));
  }
});
