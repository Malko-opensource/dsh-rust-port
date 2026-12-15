import assert from 'node:assert/strict';
import {test} from 'node:test';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {firstPassModule,writeFirstPass} from './first-pass.mjs';
import {firstPassIntersection} from './port-completion.mjs';

test('first pass publishes implemented code and records unlinked source modules',()=>{
  const root=mkdtempSync(join(tmpdir(),'port-first-'));
  const inputs=[
    ['runtime','packages/config/values/src/model.ts',"import {start} from './other'; export const limit=3; start();"],
    ['ui','packages/client/example/src/client/label.ts',"import {get} from './state'; export const label=(name:string)=>get(name);"],
    ['ui','packages/client/example/src/client/noop.ts',"export interface State { open:boolean }"],
    ['ui','packages/client/example/src/client/legacy.ts',"import {useEffect} from 'react'; export function old(){useEffect(()=>{});}"],
    ['ui','packages/client/example/src/client/Main.tsx',"export function Main(){return <div>view</div>;}"],
  ];
  const records=inputs.map(([track,path])=>({track,path,blob:'fixture'}));
  const options={root,revision:'fixture',records,sources:new Map(inputs.map(([,p,t])=>[p,Buffer.from(t)])),initial:new Map()};
  try{
    const report=writeFirstPass(options);
    assert.deepEqual(report.byKind,{rust:1,svelte:1,'browser-js':1});
    assert.equal(report.withoutOutput,2);
    const folder=join(root,'first-pass'),manifest=JSON.parse(readFileSync(join(folder,report.manifest)));
    const [first,second]=manifest.files;
    const pathOf=target=>join(folder,report.manifest,'..',target);
    assert.match(readFileSync(pathOf(first.outputs[0]),'utf8'),/const C_limit/);
    assert.deepEqual(second.imports,['./state']);
    assert.doesNotMatch(readFileSync(pathOf(second.outputs[0]),'utf8'),/name:string/);
    writeFileSync(pathOf(first.outputs[0]),'changed');
    assert.deepEqual(writeFirstPass(options),report);
    assert.match(readFileSync(pathOf(first.outputs[0]),'utf8'),/const C_limit/);
    assert(manifest.files.filter(r=>!r.outputs.length).every(r=>r.diagnostics.length));
    const bad=firstPassModule({track:'ui',path:'t.ts'},Buffer.from("export const sys=import('node:fs')"),new Map());
    assert.equal(bad.files.size,0);
  }finally{rmSync(root,{recursive:true,force:true});}
});

test('source-level progress distinguishes drafts from product closure on the same pinned inputs',()=>{
  const product=new Map([['a',{blob:'a0',covered:true}],['b',{blob:'b0',covered:false}],['c',{blob:'c0',covered:true}],['d',{blob:'d0',covered:false}]]);
  const rows=['a','b','c','d','z'].map((path,i)=>({path,gitBlob:path+'0',outputs:i<2?['item']:[]}));
  assert.deepEqual(firstPassIntersection(rows,product),{coveredWithOutput:1,coveredWithoutOutput:1,pendingWithOutput:1,pendingWithoutOutput:1,outsideProductInputs:1});
  assert.throws(()=>firstPassIntersection([rows[0],rows[0]],product),/Duplicate/);
  assert.throws(()=>firstPassIntersection([{...rows[0],gitBlob:'stale'}],product),/differs/);
});

test('string splitting emits limited UTF-16 operations, lazy defaults, and reusable parts',()=>{
  const source = `
    export function first(input:string, limit:number, fallback:string):string {
      const [head = fallback] = input.trimStart().split(",", limit);
      return head.trimRight();
    }
    export function count(input:string):number {
      const parts = input.split(",");
      let count = 0;
      for (const part of parts) {
        if (part.trimEnd()) count += 1;
      }
      return count + parts.length;
    }
    export function unseparated(input:string):string {
      return input.split().join(",");
    }
  `;
  const output = firstPassModule(
    {track:'runtime',path:'packages/example/src/parts.ts'}, Buffer.from(source), new Map()
  );
  const code = [...output.files.values()].find(code => code.includes('fn f_first'));
  assert.match(code, /split_units_limited\(.*p_limit\)/);
  assert.match(code, /get\(0\)\.cloned\(\)\.unwrap_or_else\(\|\| \(p_fallback\)\.to_vec\(\)\)/);
  assert.match(code, /scalar_ops::trim_(?:start|end)/);
  assert.match(code, /for it_part in &\(v_parts\)/);
  assert.match(code, /v_parts\)\.len\(\)/);
  assert.match(code, /vec!\[\(p_input\)\.to_vec\(\)\]/);
});

test('local constants include original source ranges and preserve private names and JS primitive values',()=>{
  const source=String.raw`import {external} from './other';
    const BASE=128, LIMIT=BASE*2, minus=-0, s='\ud800', bad=external.length;
    const shared=2; export {shared as x}; const def=1; export default (def);
    export function size(){return LIMIT;}`;
  const path='packages/boot/t/src/t.ts',row={path,track:'runtime'};
  const result=firstPassModule(row,Buffer.from(source),new Map());
  const [{target,bindings}]=result.fragments.filter(x=>x.kind==='local-primitive-constants');
  assert.deepEqual(bindings.map(x=>x.name),['BASE','LIMIT','minus','s']);
  assert.deepEqual(bindings[1].dependencies,['BASE']);
  assert.equal(source.slice(...bindings[1].range),'LIMIT=BASE*2');
  const code=result.files.get(target);
  assert.match(code,/LOCAL_LIMIT: f64 = f64::from_bits\(0x4070000000000000\)/);
  assert.match(code,/LOCAL_minus: f64 = f64::from_bits\(0x8000000000000000\)/);
  assert.match(code,/LOCAL_s: &\[u16\] = &\[55296\]/);
});
