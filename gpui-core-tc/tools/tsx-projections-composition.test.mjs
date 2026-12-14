import assert from 'node:assert/strict';
import test from 'node:test';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,writeFileSync,mkdirSync,rmSync,symlinkSync,copyFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,posix} from 'node:path';
import {fileURLToPath} from 'node:url';
import {compile,compileModule} from 'svelte/compiler';
import ts from 'typescript';
import {tsxProjections} from './tsx-projections.mjs';
import {projectViewGraph} from './tsx-projections-graph.mjs';

const prelude="import {useId as identify} from 'react';";
const wrapper=prelude+'const useMarker=()=>`shape_${identify().replace(/[^\\w-]/g,"")}`;';
const glyph=wrapper+[
  'export const Glyph=({label}:{label:string})=>{',
  'const key=useMarker(); return <svg aria-label={label}><defs>',
  '<clipPath id={`${key}_clip`}><rect width={3}/></clipPath></defs>',
  '<g clipPath={`url(#${key}_clip)`}><path d="M0 0"/></g>',
  '<foreignObject width="20" height="10"><div style={{width:"100%",height:"50%"}}>{label}</div></foreignObject></svg>};',
].join('');
const pair=glyph+`export function Pair({label}:{label:string}){return <section><Glyph label={label}/><Glyph label={label}/></section>}`;

test('opaque DOM ids remain per instance and cannot escape into data, text, other components or dangling references',()=>{
  const r=tsxProjections('a.tsx',pair);
  assert.equal(r.whole,true,r.diagnostics.join('\n'));
  for(const c of r.components){
    assert.deepEqual(c.opaqueIds,[['shape_','_clip']]);compile(r.output.get(c.target),{filename:c.target});
  }
  for(const jsx of ['<span>{key}</span>','<span data-id={key} id={key}/>','<span title={key} id={key}/>',
    '<span aria-labelledby={key}/>','<div><i id={key}/><i id={key}/></div>',
    '<div aria-labelledby={key}>{true ? <i id={key}/> : null}</div>','<View id={key}/>','<span id={key} aria-labelledby={`pre${key}`}/>']){
    const bad=tsxProjections('unsafe.tsx',wrapper+'export function Bad(){const key=useMarker();return '+jsx+'}');
    assert.equal(bad.components.length,0,jsx);
  }
  assert.equal(tsxProjections('x.tsx',glyph.replace('/[^\\w-]/g','/./g')).whole,false);
  assert.equal(tsxProjections('x.tsx',glyph.replace('width:"100%"','width:"3%; color:red"')).whole,false);
});

test('a demanded independent JSX owner acquires its own complete Svelte entry; opaque or unused candidates do not publish targets',()=>{
  const owner='draw/Pictures.tsx',view='client/View.tsx',dep='unused/Pictures.tsx';
  const choices="export const A=({size}:{size:number})=><i data-size={size}/>;export const B=({size}:{size:number})=><span data-size={size}/>;";
  const child="import {A,B} from '../draw/Pictures.tsx';export function View({kind,size}:{kind:'a'|'b';size:number}){switch(kind){case 'a':return <A size={size}/>;case 'b':return <B size={size}/>}}";
  function project(src=choices,consumer=child,coverage='full'){
    const sources=new Map([[owner,src],[view,consumer],[dep,choices]]),additional=new Map();
    const row=path=>({path,track:'ui',coverage,targets:['app/src/other/'+path+'.js']});
    const owners=[row(owner),row(dep)],output=new Map(owners.map(r=>[r.targets[0],'export const renderer = 1;']));
    const result=projectViewGraph(new Map([[view,consumer]]),{sources,output,owners,
      resolvePath:(p,s)=>posix.join(posix.dirname(p),s),supplementalViews:additional}).get(view);
    return {result,additional};
  }
  const {result,additional}=project();
  assert.equal(result.whole,true,result.diagnostics.join('\n'));
  assert.deepEqual([...additional.keys()],[owner]);
  assert.equal(additional.get(owner).whole,true);
  assert.deepEqual(new Set(result.components[0].links),new Set(additional.get(owner).components.map(c=>c.target)));
  for(const r of [result,additional.get(owner)])for(const c of r.components)for(const generate of ['client','server'])compile(r.output.get(c.target),{filename:c.target,generate});
  for(const [src,consumer,coverage] of [[choices,child,'partial'],["import './register';"+choices,child,'full'],
    [choices+'export const state=7;',child,'full'],[choices,child.replace('<A size={size}/>','<A unknown={size}/>'),'full'],
    [choices,child.replace('import {A,B}', 'import {A,A as B}'),'full']]){
    const probe=project(src,consumer,coverage);
    assert.equal(probe.result.whole,false);assert.equal(probe.additional.size,0);
  }
});

test('a registered native HTML child seat requires matching source, parent, and zero-argument snippet invocation',()=>{
  const path='Badge.tsx',entry='View.tsx',target='app/src/controls/Badge.svelte';
  const source='export function Badge({children}:{children:any}){return <span>{children}</span>}';
  const consumer="import {Badge} from './Badge.tsx';export function View(){return <Badge><i/></Badge>}";
  const converted='<script>let {children}=$props();</script>{#snippet content(node)}{#if typeof node==="function"}{@render node()}{/if}{/snippet}<span>{@render content(children)}</span>';
  function inspect(src,render){
    const knownViews=new Map([[path,new Map([['Badge',target]])]]);
    return projectViewGraph(new Map([[entry,consumer]]),{sources:new Map([[path,src],[entry,consumer]]),
      output:new Map([[target,render]]),knownViews,resolvePath:(p,s)=>posix.join(posix.dirname(p),s)}).get(entry);
  }
  const valid=inspect(source,converted);
  assert.equal(valid.components.length,1,valid.diagnostics.join('\n'));
  assert.deepEqual(valid.components[0].links,[target]);
  for(const [src,render] of [[source,converted.replaceAll('span','div')],[source,converted.replace('node()','node(1)')],
    [source.replace('<span>{children}</span>','<svg><span>{children}</span></svg>'),converted]]){
    assert.equal(inspect(src,render).components.length,0);
  }
});

test('opaque SVG references retain distinct instances, SSR hydration identity and HTML descendants across prop updates',{skip:process.platform!=='win32'},()=>{
  const result=tsxProjections('shapes.tsx',pair),work=mkdtempSync(join(tmpdir(),'tsx-id-composition-'));
  assert.equal(result.whole,true,result.diagnostics.join('\n'));
  try{
    symlinkSync(fileURLToPath(new URL('../node_modules',import.meta.url)),join(work,'node_modules'),'junction');
    writeFileSync(join(work,'package.json'),'{"type":"module"}');
    writeFileSync(join(work,'original.js'),ts.transpileModule(pair,{fileName:'shapes.tsx',compilerOptions:{
      target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText);
    for(const generate of ['client','server']){
      const dir=join(work,generate);mkdirSync(dir);
      for(const c of result.components){
        const code=compile(result.output.get(c.target),{filename:c.target,generate}).js.code;
        writeFileSync(join(dir,c.name+'.js'),code.replace(/(\.\/\w+)\.svelte(?=["'])/g,'$1.js'));
      }
    }
    const hydration=`import {hydrate,flushSync,unmount} from 'svelte';
      import Pair from './Pair.js';export function start(target){let props=$state({label:'before'});
      const view=hydrate(Pair,{target,props});flushSync();return {update(){flushSync(()=>{props.label='after';});},end(){return unmount(view);}};}`;
    writeFileSync(join(work,'client/hydrate.js'),compileModule(hydration,{filename:'hydrate.svelte.js',generate:'client'}).js.code);
    for(const file of ['tsx-projections-id.fixture.mjs','tsx-projections-id-dom.mjs'])
      copyFileSync(fileURLToPath(new URL('./'+file,import.meta.url)),join(work,file));
    writeFileSync(join(work,'patterns.json'),JSON.stringify(result.components.find(c=>c.name==='Pair').opaqueIds));
    const probe=join(work,'tsx-projections-id.fixture.mjs');
    for(const args of [[probe,'server'],['--conditions=browser',probe,'client']])execFileSync(process.execPath,args,{cwd:work,stdio:'inherit'});
  }finally{rmSync(work,{recursive:true,force:true});}
});
