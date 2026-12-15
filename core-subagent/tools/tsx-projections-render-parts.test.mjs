import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {compile} from 'svelte/compiler';
import {projectViewGraph} from './tsx-projections-graph.mjs';
import {materializeViewMounts,requestedViewMounts} from './product-view-mounts.mjs';

const path='pkg/Chooser.tsx',css='pkg/Chooser.module.css',targetCss='app/src/ported/'+css;
const source=`import styles from './Chooser.module.css';import {useState} from 'react';
export function Chooser({name,more}:{name:string|number|false|null;more:string}){
  const [active,update]=useState(false);
  return <main><button onClick={()=>update(!active)}/><div className={styles.copy}>
    <h2 title={name}>{name}</h2><p>{more}</p></div></main>;
}`;
function project(src){
  const bytes=Buffer.from(src),files=new Map([[path,bytes]]);
  const output=new Map([[targetCss,Buffer.from('.copy{}')]]);
  const result=projectViewGraph(new Map([[path,bytes]]),{sources:files,resolvePath:()=>undefined,slotOutlets:{},
    optionsFor:()=>({styles:new Set([css])}),output,renderParts:true});
  return {bytes,output,result,row:result.get(path)};
}
test('capture sites keep scalar reads and their occurrence order, while the hook and button stay in their original owner',()=>{
  const {bytes,row,result,output}=project(source);
  assert.deepEqual(row.components,[]);assert.equal(row.whole,false);
  assert.equal(row.renderParts.length,1);
  const [part]=row.renderParts;
  assert.equal(part.owner,'Chooser');assert.deepEqual(part.inputs.map(i=>i.expression),['name','name','more']);
  for(const i of part.inputs)assert.equal(source.slice(i.start,i.end),i.expression);
  const code=row.output.get(part.target);
  for(const generate of ['client','server']){
    const {js}=compile(code,{filename:part.target,generate});
    const reads=generate==='client'?[...js.code.matchAll(/\$\$props\.(value[0-9]+)/g)].map(m=>m[1]):undefined;
    if(reads)assert.deepEqual(reads,['value0','value1','value2']);
    assert.match(js.code,generate==='client'?/\[\[\$\$props\.value0, \$\$props\.value1, \$\$props\.value2\]\]/:/\[\[value0, value1, value2\]\]/);
  }
  assert.match(code,/<h2 /);assert.doesNotMatch(code,/useState|button|update/);
  function check(call){
    const user='app/src/Picker.svelte';
    const page='<script>import {'+part.name+' as Label} from "./projected-ui/pkg/Chooser/mounted.js";let {name,more}=$props()</script>'+call;
    const blob=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
    return materializeViewMounts(requestedViewMounts(new Map([[user,page]])),result,{
      records:new Map([[path,{blob}]]),sources:new Map([[path,bytes]]),output:new Map(output)});
  }
  assert.equal(check('<Label value0={name} value1={name} value2={more}/>')[0].components[0].renderPart.name,part.name);
  assert.throws(()=>check('<Label value0={name} value2={more} value1={name}/>'),/Unverified component signature/);
  assert.throws(()=>check('<Label value0={name} value1={more} value2={name}/>'),/Unverified component signature/);
});
test('refs, native callbacks, unknown React children, unproven calls, DOM accessors and contextual namespaces stay outside independently emitted markup',()=>{
  const src=`import {useEffect} from 'react';export function Page({arg,action,data}:{arg:unknown;action:()=>string;data:{get title():string}}){
   useEffect(action);return <section onClick={action}>
     <span ref={arg}><em>{arg}</em></span>
     <label><b>{action()}</b></label><aside><p>{data.title}</p></aside>
     <svg onClick={action}><g><path d="M0 0"/></g></svg>
   </section>}`;
  assert.deepEqual(project(src).row.renderParts,[]);
});
test('a complete original component keeps its ordinary contract and is never counted as extracted markup',()=>{
  const result=project('export function Panel({name}:{name:string}){return <div><span>{name}</span></div>}');
  assert.equal(result.row.whole,true);
  assert.deepEqual(result.row.components.map(c=>c.name),['Panel']);assert.deepEqual(result.row.renderParts,[]);
});
