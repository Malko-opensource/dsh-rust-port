import assert from 'node:assert/strict';
import test from 'node:test';
import {posix} from 'node:path';
import {compile} from 'svelte/compiler';
import {projectViewGraph} from './tsx-projections-graph.mjs';
import {projectionInputCases} from './tsx-projections.mjs';

const resolvePath=(parent,spec)=>spec.startsWith('.')?posix.join(posix.dirname(parent),spec):undefined;
function graph(entries,options={}){
  const sources=new Map(entries);
  const pending=new Map([...sources].filter(([p])=>p.endsWith('.tsx')&&!p.startsWith('owned/')));
  return projectViewGraph(pending,{sources,output:new Map(),resolvePath,...options});
}
const leaf=['leaf/Cell.tsx','export function Cell({text}:{text:string}){return <span>{text}</span>}'];
const middle=['middle/Middle.tsx',`import View from '../exports/default.ts';
  export function Middle({value}:{value:string}){return <View text={value}/>}`];
const top=['consumer/Top.tsx',`import { Renamed as Own } from '../exports/middle.ts';
  export function Top({value}:{value:string}){return <article><Own value={value}/></article>}`];
const barrel=['exports/default.ts',"export {Cell as default} from '../leaf/Cell.tsx'"];
const alias=['exports/middle.ts',"export {Middle as Renamed} from '../middle/Middle.tsx'"];

test('reverse-order consumer chains reach a fixed point with original default/named aliases and facade initialization',()=>{
  const entries=[top,middle,alias,barrel,leaf];
  for(const order of [entries,[...entries].reverse()]){
    const results=graph(order);
    for(const [path] of [leaf,middle,top])assert.equal(results.get(path).whole,true,results.get(path).diagnostics.join('\n'));
    for(const [parent,child] of [[top,middle],[middle,leaf]]){
      const p=results.get(parent[0]),v=p.components[0],c=results.get(child[0]).components[0];
      assert.deepEqual(v.links,[c.target]);
      const facade=[...p.output].find(([k])=>k.endsWith('/index.js'))[1];
      assert.ok(facade.includes(posix.relative(posix.dirname(v.target),posix.join(posix.dirname(c.target),'index.js'))));
      compile(p.output.get(v.target),{filename:v.target});
    }
  }
});

test('ambiguous, opaque, cyclic and private exports never satisfy a component import',()=>{
  const other=['leaf/Other.tsx','export function Cell(){return <strong/>}'];
  const use=s=>['consumer.tsx',`import { x as Widget } from './barrel.ts'; export function Consumer(){return <Widget ${s}/>} `];
  for(const b of [
    ["export * from './one.ts'; export * from './two.ts'"],
    ["export * from './loop.ts'"],
    ["export {Cell as x} from './absent.tsx'"],
    ["export type {Cell as x} from './leaf/Cell.tsx'"],
    ["export {default as x} from './one.ts'"],
    ["export * from './one.ts';export * from './missing.ts'"],
  ]){
    const results=graph([use(''),leaf,other,['barrel.ts',b[0]],['loop.ts',"export * from './barrel.ts'"],
      ['one.ts',"export {Cell as x} from './leaf/Cell.tsx'"],['two.ts',"export {Cell as x} from './leaf/Other.tsx'"]]);
    assert.equal(results.get('consumer.tsx').components.length,0,b[0]);
  }
  const shared="export {Cell as x} from './leaf/Cell.tsx'";
  const diamond=graph([use('text="ok"'),leaf,['barrel.ts',"export * from './a.ts';export * from './b.ts'"],['a.ts',shared],['b.ts',shared]]);
  assert.equal(diamond.get('consumer.tsx').whole,true);
  const extra=graph([use('missing="no"'),leaf,['barrel.ts',shared]]);
  assert.equal(extra.get('consumer.tsx').components.length,0);
  const effect=graph([use('text="ok"'),leaf,['barrel.ts',"import './register.ts';"+shared],['register.ts','globalThis.effect=true']]);
  assert.equal(effect.get('consumer.tsx').components.length,1);
  assert.equal(effect.get('consumer.tsx').whole,false);
  const invalid=graph([use('text="ok"'),leaf,['barrel.ts',shared+";export {absent} from './leaf/Cell.tsx'"]]);
  assert.equal(invalid.get('consumer.tsx').whole,false);
});

test('cross-module children use the projected parent namespace and retain partial owner initialization',()=>{
  const wrap=['Frame.tsx',`import type {ReactNode} from 'react';
    export function Frame({children}:{children:ReactNode}){return <svg>{children}</svg>}`];
  const call=['App.tsx',`import {Frame} from './Frame.tsx';export function App(){return <Frame><circle r={4}/></Frame>}`];
  const results=graph([call,wrap]);
  const parent=results.get('App.tsx');
  assert.equal(parent.components.length,1,parent.diagnostics.join('\n'));
  assert.equal(parent.whole,false);
  assert.deepEqual(parent.components[0].links,[results.get('Frame.tsx').components[0].target]);
  compile(parent.output.get(parent.components[0].target),{filename:'App.svelte'});
  const missing=graph([call,[wrap[0],'export function Frame(){return <svg/>}']]);
  assert.equal(missing.get('App.tsx').components.length,0);
});

test('the registered anchor ABI passes the action and event spread to a single native child',()=>{
  const owner='owned/Help.tsx',target='app/src/controls/Help.svelte';
  const original=`import {cloneElement} from 'react';
   export function Help({label,children}:{label:unknown;children:any}){
   return cloneElement(children,{ref:()=>{},'aria-describedby':label,onPointerEnter:()=>{},onFocus:()=>{},onClick:()=>{}})}`;
  const adapter=`<script>let {label,children}=$props();
    function attach(node){return {destroy(){}}}
    function events(own){return {...own,'aria-describedby':label,onfocus(){},onclick(){},onpointerenter(){}}}</script>
    {@render children(attach,events)}`;
  function inspect(anchor,prop='title'){
    const consumer=`import {Help as Hint} from './owned/Help.tsx';
      export function Message({title,opaque}:{title:string;opaque:unknown}){return <Hint label={${prop}}>${anchor}</Hint>}`;
    return graph([['consumer.tsx',consumer],[owner,original]],{owners:[{path:owner,targets:[target]}],staticComponents:new Map([[target,adapter]])}).get('consumer.tsx');
  }
  const r=inspect('<button title={title}>details</button>');
  assert.equal(r.whole,false);
  const source=r.output.get(r.components[0].target);
  assert.match(source,/\{#snippet children\(attachAnchor, anchorEvents\)\}<button [^>]*use:attachAnchor \{\.\.\.anchorEvents\(\{\}\)\}/);
  compile(source,{filename:r.components[0].target});
  for(const markup of ['text','<button/><span/>','<button aria-describedby="own"/>','<button onClick={()=>{}}/>'])assert.equal(inspect(markup).components.length,0);
  assert.equal(inspect('<button/>','opaque').components.length,0);
});

test('explicit aliases of projected locals are visible only under the original export name',()=>{
  const path='leaf/Named.tsx';
  const hidden=[path,'function Private({label}:{label:string}){return <span>{label}</span>} export {Private as default}'];
  const use=source=>graph([['Top.tsx',source],hidden]).get('Top.tsx');
  const good=use("import Render from './leaf/Named.tsx';export function Top(){return <Render label='ok'/>}");
  assert.equal(good.components.length,1);
  assert.equal(good.whole,false);
  assert.equal(use("import {Private} from './leaf/Named.tsx';export function Top(){return <Private label='ok'/>}").components.length,0);
});

test('whole entries retain the exact dependency facade, imported prop aliases and inherited fixture fields',()=>{
  const base='export interface Base {size?:number; className?:string}';
  const drawing='owned/drawing.tsx',shape='owned/shape.ts',target='app/src/ported/drawing.ts',typeTarget='app/src/ported/shape.ts';
  const entry='View.tsx';
  const consumer=`import './owned/drawing.tsx'; import type {Base as Dimensions} from './owned/shape.ts';
    export interface Traits extends Dimensions {active:boolean}
    export function Badge(props:Traits){
      return <svg width={props.size} className={props.className} aria-hidden={props.active}><circle r={props.size}/></svg>
    }`;
  const original='export const weight=1; export function Drawing(){return <svg/>}';
  const facade='export const weight=1; export {default as Drawing} from "./Drawing.svelte";';
  function inspect({src=base,copy=src,view=consumer,exports=facade,certified=true,hasView=true}={}){
    const output=new Map([[target,exports],[typeTarget,copy]]);
    if(hasView)output.set('app/src/ported/Drawing.svelte','<svg/>');
    return graph([[entry,view],[drawing,original],[shape,src]],{output,
      completeModules:new Map(certified?[[drawing,target]]:[]),retainedTypes:new Map([[shape,typeTarget]])}).get(entry);
  }
  const accepted=inspect();
  assert.equal(accepted.whole,true,accepted.diagnostics.join('\n'));
  const js=[...accepted.output].find(([p])=>p.endsWith('/index.js'))[1];
  const dts=[...accepted.output].find(([p])=>p.endsWith('/index.d.ts'))[1];
  assert.match(js,/^import "[^"]*\/ported\/drawing\.ts";/);
  assert.match(dts,/import type \{ Base as Dimensions \} from "[^"]*\/ported\/shape\.js";/);
  assert.match(dts,/interface Traits extends Dimensions/);
  assert.deepEqual(accepted.contracts.get('Badge').props.sort(),['active','className','size']);
  const inputs=projectionInputCases(entry,consumer,['Badge'],accepted.fixtureTypes);
  assert.match(inputs,/\["active"\]: false/);
  assert.match(inputs,/\["size"\]: 7/);
  assert.match(inputs,/\["className"\]: ""/);
  const file=accepted.components[0].target;
  for(const generate of ['server','client'])compile(accepted.output.get(file),{filename:file,generate});
  for(const change of [
    {certified:false},{hasView:false},{exports:'export const weight=1;'},
    {exports:facade+' import "./omitted.js";'},{copy:base+' // changed'},
    {src:base+'; globalThis.setup();'},{src:'export type Base=number'},
    {src:'export interface Base extends Cycle {size?:number} interface Cycle extends Base {}'},
    {src:'interface Base {size?:number}'},{src:'export interface Base<T> {size:T}'},
    {view:consumer.replace('import type {Base as Dimensions}', 'import type {Missing as Dimensions}')},
  ]){
    const partial=inspect(change);
    assert.equal(partial.whole,false,JSON.stringify(change));
    assert.ok(![...partial.output.keys()].some(p=>p.endsWith('/index.js')));
  }
});

test('a source importer and its Svelte facade initialize shared dependencies once in order and render through renamed exports',{skip:process.platform!=='win32'},async()=>{
  const {mkdtempSync,mkdirSync,rmSync,symlinkSync,writeFileSync}=await import('node:fs');
  const {tmpdir}=await import('node:os');
  const {join,dirname}=await import('node:path');
  const {fileURLToPath,pathToFileURL}=await import('node:url');
  const ts=(await import('typescript')).default;
  const {render}=await import('svelte/server');
  const {renderToStaticMarkup}=await import('react-dom/server');
  const {createElement}=await import('react');
  const {JSDOM}=await import('jsdom');
  const phase=name=>'globalThis[Symbol.for("tsx-projection-fixture-order")].push('+JSON.stringify(name)+'); export {};';
  const first=['owned/first.ts',phase('first')],second=['owned/second.ts',phase('second')];
  const entries=[[top[0],"import '../owned/first.ts';"+top[1]+"\nimport '../owned/second.ts';"],
    [middle[0],"import '../owned/first.ts';"+middle[1]],alias,barrel,leaf,first,second];
  const completeModules=new Map([[first[0],'app/src/ported/first.js'],[second[0],'app/src/ported/second.js']]);
  const output=new Map([first,second].map(([p,s])=>[completeModules.get(p),s]));
  const results=graph(entries,{completeModules,output});
  const tmp=mkdtempSync(join(tmpdir(),'tsx-linked-views-'));
  const write=(file,code)=>{const dest=join(tmp,file);mkdirSync(dirname(dest),{recursive:true});writeFileSync(dest,code);};
  const phases=Symbol.for('tsx-projection-fixture-order');
  try{
    symlinkSync(fileURLToPath(new URL('../node_modules',import.meta.url)),join(tmp,'node_modules'),'junction');
    write('package.json','{"type":"module"}');
    for(const [file,source] of output)write(file,source);
    for(const [path,source] of entries){
      const js=ts.transpileModule(source,{fileName:path,compilerOptions:{jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.ESNext,
        target:ts.ScriptTarget.ES2022,rewriteRelativeImportExtensions:true}}).outputText;
      write('original/'+path.replace(/\.tsx?$/,'.js'),js);
    }
    for(const r of results.values())for(const [file,data] of r.output){
      if(file.endsWith('.d.ts'))continue;
      const view=file.endsWith('.svelte');
      const code=view?compile(data,{filename:file,generate:'server'}).js.code:data;
      write(file+(view?'.js':''),code.replace(/(["'])([^"']*\.svelte)\1/g,'$1$2.js$1'));
    }
    globalThis[phases]=[];
    const {Top:Original}=await import(pathToFileURL(join(tmp,'original/consumer/Top.js')).href);
    assert.deepEqual(globalThis[phases],['first','second']);
    globalThis[phases]=[];
    const facade=[...results.get(top[0]).output.keys()].find(p=>p.endsWith('/index.js'));
    const {Top:Port}=await import(pathToFileURL(join(tmp,facade)).href);
    assert.deepEqual(globalThis[phases],['first','second']);
    const shape=html=>{
      const doc=new JSDOM('<body>'+html+'</body>');
      try{const el=doc.window.document.querySelector('article > span');return [el.namespaceURI,el.textContent];}
      finally{doc.window.close();}
    };
    for(const value of ['first','','끝 & <']){
      assert.deepEqual(shape(render(Port,{props:{value}}).body),shape(renderToStaticMarkup(createElement(Original,{value}))));
    }
  }finally{delete globalThis[phases];rmSync(tmp,{recursive:true,force:true});}
});
