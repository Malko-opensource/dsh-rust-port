import test from 'node:test';
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync, readFileSync, writeFileSync, rmSync, copyFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import ts from 'typescript';
import {compile, compileModule} from 'svelte/compiler';
import {tsxProjections} from './tsx-projections.mjs';

const root=fileURLToPath(new URL('../',import.meta.url)),file='examples/View.tsx';
const media=`import {useState as remember} from 'react';
  export function View({src}:{src:string}) {
    const [failed, setFailed] = remember<string>();
    return failed === src ? <span>Failed</span> : <img src={src} draggable={false} onError={() => {setFailed(src)}} />;
  }`;
const slots=`import type {ReactNode as Content} from 'react';
  function Seat({before}: {before?: Content}) {return <div>{before !== undefined && <span>{before}</span>}</div>}
  export function Screen({label}: {label:string}) {return <Seat before={<strong>{label}</strong>} />}`;

const options={reactNodeTypes:'app/src/presentation-types.d.ts'};
const project=src=>tsxProjections(file,src,options);
const named=(r,n)=>r.components.find(c=>c.name===n);
const code=(r,n)=>r.output.get(named(r,n).target);
function checkOutputs(r){
  for(const c of r.components)for(const generate of ['client','server'])compile(r.output.get(c.target),{filename:c.target,generate});
}

test('image fallback state is instance-owned and only its original event may call the setter',()=>{
  const result=project(media);
  assert.equal(result.whole,true,result.diagnostics.join('\n'));checkOutputs(result);
  assert.match(code(result,'View'),/\$state.raw\(undefined\)/);
  for(const src of [
    media.replace('remember<string>()','remember(compute())'),
    media.replace('setFailed(src)','setFailed(() => src)'),
    media.replace('setFailed(src)','(setFailed)(src)'),
    media.replace('onError={() =>','onError={(event) =>'),
    media.replace('<span>Failed</span>','<img alt="failed" />'),
    media.replace('failed === src','leak(setFailed) || failed === src'),
    media.replace("from 'react'","from './lookalike'"),
  ])assert.equal(named(project(src),'View'),undefined);
});

test('named content slots follow the imported type symbol, presence guards and namespace',()=>{
  const result=project(slots);
  assert.ok(named(result,'Screen'),result.diagnostics.join('\n'));checkOutputs(result);
  assert.deepEqual(named(result,'Seat').namedContent,{before:'html'});
  assert.match(code(result,'Screen'),/\{#snippet contentSlot/);
  for(const src of [slots.replace("from 'react'","from './foreign'"),
    slots.replace('return <div>', 'const escaped={before};return <div>'),
    slots.replace('before !== undefined','typeof before === "function"'),
    slots.replace('<span>{before}</span>','<svg>{before}</svg>').replace('</div>','{before}</div>')]){
    assert.equal(named(project(src),'Seat'),undefined);
  }
  const eager=slots.replace('{label}</strong>', '{unproven()}</strong>');
  assert.equal(named(project(eager),'Screen'),undefined);
});

test('the pinned context-menu image fallback reacts to failure, source replacement and remount like the source', {skip:process.platform!=='win32'},()=>{
  const path='packages/client/ui-open-in-app/src/client/context-menus.tsx';
  const bytes=readFileSync(join(root,'upstream/tsx-projections',path),'utf8');
  const original=ts.createSourceFile(path,bytes,ts.ScriptTarget.Latest,true);
  const fn=original.statements.find(st=>ts.isFunctionDeclaration(st)&&st.name?.text==='ContextMenuApplicationIcon');
  assert.ok(fn);
  // The fallback is a visual marker in both harnesses. The actual pinned
  // function owns all requested-image, event, state and source comparisons.
  const sample="import {useState} from 'react';\nfunction IconRightUpOutlineRegular(){return <span>fallback</span>}\n"+fn.getText(original);
  const result=project(sample),content=project(slots);
  assert.ok(named(result,'ContextMenuApplicationIcon'),result.diagnostics.join('\n'));
  const temp=mkdtempSync(join(root,'node_modules','.tsx-media-'));
  try{
    writeFileSync(join(temp,'package.json'),'{"type":"module"}');
    for(const [name,src,r] of [['media',sample,result],['slots',slots,content]]){
      writeFileSync(join(temp,name+'.js'),ts.transpileModule(src,{fileName:'sample.tsx',
        compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText);
      for(const c of r.components)writeFileSync(join(temp,c.name+'.js'),
        compile(r.output.get(c.target),{filename:c.target,generate:'client'}).js.code.replace(/(\.\/\w+)\.svelte(?=["'])/g,'$1.js'));
    }
    const mount=readFileSync(new URL('./ui-test/mount.svelte.js',import.meta.url),'utf8');
    writeFileSync(join(temp,'mount.js'),compileModule(mount,{filename:'mount.svelte.js',generate:'client'}).js.code);
    copyFileSync(new URL('./tsx-projections-media.fixture.mjs',import.meta.url),join(temp,'compare.mjs'));
    execFileSync(process.execPath,['--conditions=browser',join(temp,'compare.mjs')],{cwd:temp,stdio:'inherit'});
  }finally{rmSync(temp,{recursive:true,force:true});}
});

test('a string key resets only its local media instance and load/error handlers stay in that instance',()=>{
  const source=`import {useState} from 'react';
  function Picture({src}:{src:string}){const [phase,setPhase]=useState('loading');
    return <span>{phase!=='failed'&&<img src={src} decoding="async" onError={()=>setPhase('failed')} onLoad={()=>setPhase('ready')}/>}
      {phase!=='ready'&&<span role="status">{phase==='loading'?'Loading':'Failed'}</span>}</span>}
  export function Gallery({src}:{src:string}){return <Picture key={src} src={src}/>}
  `;
  const result=project(source);assert.equal(result.whole,true,result.diagnostics.join('\n'));checkOutputs(result);
  assert.match(code(result,'Gallery'),/\{#key src\}/);
  for(const raw of [source.replace('key={src}','key={String(src)}'),source.replace('key={src} src={src}','src={src} key={src}'),
    source.replaceAll('src:string','src:string|number')])assert.equal(named(project(raw),'Gallery'),undefined);
  assert.equal(named(project(source.replace('onLoad={()=>','onLoad={event=>')),'Picture'),undefined);
});
