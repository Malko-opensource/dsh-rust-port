import assert from 'node:assert/strict';
import test from 'node:test';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,readFileSync,writeFileSync,rmSync,copyFileSync} from 'node:fs';
import {basename,dirname,join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import ts from 'typescript';
import {compile,compileModule} from 'svelte/compiler';
import {tsxProjections} from './tsx-projections.mjs';

const path='sample/View.tsx',root=fileURLToPath(new URL('../',import.meta.url));
const project=(src,opts)=>tsxProjections(path,src,opts);
const artwork=`const shape={line:<path d="M1 2"/>,dot:<circle r="2"/>};
  export function View({kind}:{kind:'line'|'dot'|'off'}){
    if(kind==='off')return <i/>;
    const size=12;
    return <svg width={size}>{shape[kind]}</svg>;
  }`;
const choice=`export function View({state}:{state:'first'|'second'|'third'}){
  return <svg>{state==='first'?<path d="M1 2" strokeWidth={1.5}/>:state==='second'?
    <path d="M3 4" fill="none"/>:<path d="M5 6" strokeLinecap="round"/>}</svg>
}`;
const inspect=(r,name='View')=>r.output.get(r.components.find(c=>c.name===name)?.target);
function check(r){
  for(const c of r.components)for(const generate of ['client','server'])
    compile(r.output.get(c.target),{filename:c.target,generate});
}
test('finite-key JSX tables follow checked control-flow narrowing and retain only static owned artwork',()=>{
  const r=project(artwork);
  assert.equal(r.whole,true,r.diagnostics.join('\n'));
  assert.match(inspect(r),/=== "dot"/);assert.match(inspect(r),/=== "line"/);check(r);
  for(const src of [
    artwork.replace('if(kind===\'off\')return <i/>;',''),
    artwork.replace('kind:\'line\'|\'dot\'|\'off\'','kind:string'),
    artwork.replace('const shape','export const shape'),
    artwork+'export {shape as registry}',
    artwork+'globalThis.keep={shape};',
    artwork+'globalThis.keep=shape;',
    artwork+"(shape['line'] as any)=<i/>;",
    artwork+"delete shape['line']!;",
    artwork+"eval('shape.line = null');",
    artwork.replace('r="2"','r={compute()}'),
    artwork.replace('dot:<circle r="2"/>','dot:<path d="M3 4"/>'),
    artwork.replace('const size=12','const size=readSize()'),
    artwork.replace("if(kind==='off')return <i/>","if(kind==='off')return <i title={size}/>"),
    artwork.replace("if(kind==='off')return <i/>","if(kind==='off')return <svg/>"),
    artwork.replace('{shape[kind]}','<g data-value={shape[kind]} />'),
  ])assert.equal(inspect(project(src)),undefined,src);
});
test('retained CSS supplies a scalar lookup at original module evaluation, including missing styles',()=>{
  const src=`import css from './palette.module.css';
    import clsx from 'clsx';
    const tones={on:css.active,off:undefined};
    export function View({tone}:{tone:'on'|'off'}){return <span className={clsx(css['base'],tones[tone])}/>}
  `;
  const opts={styles:new Set(['sample/palette.module.css']),clsxVersion:'2.1.1'};
  const r=project(src,opts);
  assert.equal(r.whole,true,r.diagnostics.join('\n'));check(r);
  const helpers=[...r.output].find(([name])=>name.endsWith('/values.js'))[1];
  assert.match(helpers,/import css from "[^"]+ported\/sample\/palette.module.css"/);
  assert.match(helpers,/on: css\.active, off: undefined/);
  assert.equal(inspect(project(src,{...opts,styles:new Set()})),undefined);
  assert.equal(inspect(project(src.replace('off:undefined','off:read()'),opts)),undefined);
  for(const mutation of ["css.active='changed';","keep(css);","Reflect.set(css,'active','changed');"]){
    assert.equal(inspect(project(src.replace('const tones',mutation+'const tones'),opts)),undefined);
  }
  assert.equal(inspect(project(src+"tones['on']='changed';",opts)),undefined);
});
test('nested conditionals with static leaf SVG attributes share one element across branch changes',()=>{
  const r=project(choice);
  assert.equal(r.whole,true,r.diagnostics.join('\n'));check(r);
  const code=inspect(r);
  assert.equal(code.match(/<path /g)?.length,1);assert.match(code,/"stroke-width":1.5/);
  assert.match(code,/"stroke-linecap":"round"/);
});
// Route only imported module specifiers, leaving both renderer bodies untouched.
function relink(code, targets){
  const js=ts.createSourceFile('module.js',code,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  for(const statement of [...js.statements].reverse()){
    if(!(ts.isImportDeclaration(statement)||ts.isExportDeclaration(statement))||!statement.moduleSpecifier)continue;
    const spec=statement.moduleSpecifier,target=targets(spec.text);
    if(target)code=code.slice(0,spec.getStart(js))+JSON.stringify(target)+code.slice(spec.end);
  }
  return code;
}
test('three pinned icon components match their emitted Svelte files, state changes and SVG node reuse', {skip:process.platform!=='win32'},async()=>{

  const pinned='packages/experimental/client-ui-forge/src/client/glyphs.tsx';
  const file=join(root,'upstream/tsx-projections',pinned);
  const source=ts.createSourceFile(file,readFileSync(file,'utf8'),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const names=new Set(['FileMark','FILE_MARKS','FileMarkGlyph']);
  const selected=source.statements.filter(s=>names.has(s.name?.text)||
    ts.isVariableStatement(s)&&s.declarationList.declarations.some(d=>names.has(d.name.text)));
  assert.equal(selected.length,3);
  const original="import type {ReactNode} from 'react';\n"+selected.map(s=>s.getText(source)).join('\n');
  const temp=mkdtempSync(join(root,'node_modules','.tsx-lookups-'));
  try{
    writeFileSync(join(temp,'package.json'),'{"type":"module"}');
    for(const [id,src,name] of [['marks',original,'FileMarkGlyph'],['branch',choice,'View'],['guards',artwork,'View']]){
      writeFileSync(join(temp,id+'-react.js'),ts.transpileModule(src,{fileName:'example.tsx',compilerOptions:{
        module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText);
      const realTarget=join(root,'app/src/projected-ui',pinned.replace(/\.tsx$/,''),name+'.svelte');
      const text=id==='marks'?readFileSync(realTarget,'utf8'):inspect(project(src));
      writeFileSync(join(temp,id+'-svelte.js'),compile(text,{filename:name+'.svelte',generate:'client'}).js.code);
    }
    // Share the exact retained CSS module under the Vite class-name transform.
    const {preprocessCSS,resolveConfig}=await import('vite');
    const cssPath=join(root,'app/src/ported',dirname(pinned),'Forge.module.css');
    const cssConfig=await resolveConfig({root,configFile:false,logLevel:'silent'},'build');
    const css=await preprocessCSS(readFileSync(cssPath,'utf8'),cssPath,cssConfig);
    assert.ok(css.modules?.checkGlyph);
    writeFileSync(join(temp,'palette.js'),'export default '+JSON.stringify(css.modules));
    const iconOwner='packages/client/ui-primitives/src/client/icons/';
    const originalIcons=join(root,'upstream/adapters',iconOwner),portedIcons=join(root,'app/src/ported',iconOwner);
    const js=(src,file)=>ts.transpileModule(src,{fileName:file,compilerOptions:{
      module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText;
    for(const [tag,owner] of [['react',originalIcons],['svelte',portedIcons]]){
      writeFileSync(join(temp,tag+'-artwork.js'),js(readFileSync(join(owner,'artwork.ts'),'utf8'),'artwork.ts'));
    }
    writeFileSync(join(temp,'original-icons.js'),relink(js(readFileSync(join(originalIcons,'index.tsx'),'utf8'),'index.tsx'),
      s=>s==='./artwork.ts'?'./react-artwork.js':undefined));
    const iconTargets=new Map();
    function writePort(name,file){
      const contents=compile(readFileSync(file,'utf8'),{filename:file,generate:'client'}).js.code;
      const imported=relink(contents,s=>{
        if(s.endsWith('/artwork.ts'))return './svelte-artwork.js';
        if(s.endsWith('/Forge.module.css'))return './palette.js';
        if(s==='./values.js')return './glyph-values.js';
        if(s.endsWith('.svelte')){
          const target=resolve(dirname(file),s),id=basename(s,'.svelte');
          iconTargets.set(id,target);return './'+id+'.js';
        }
      });
      writeFileSync(join(temp,name+'.js'),imported);
    }
    const glyphDir=join(root,'app/src/projected-ui',pinned.replace(/\.tsx$/,''));
    writeFileSync(join(temp,'glyph-values.js'),relink(readFileSync(join(glyphDir,'values.js'),'utf8'),
      s=>s.endsWith('/Forge.module.css')?'./palette.js':undefined));
    const checkNodes=source.statements.filter(st=>st.name?.text==='CheckGlyph'||ts.isVariableStatement(st)&&
      st.declarationList.declarations.some(d=>d.name.text==='CHECK_TONE'));
    assert.equal(checkNodes.length,2);
    const checkOriginal="import css from './palette.js';import clsx from 'clsx';import {IconCheckCircleFillRegular} from './original-icons.js';\n"+
      checkNodes.map(s=>s.getText(source)).join('\n');
    writeFileSync(join(temp,'checks-react.js'),js(checkOriginal,'checks.tsx'));
    writePort('checks-svelte',join(glyphDir,'CheckGlyph.svelte'));
    const shortcut='packages/client/ui-shortcuts/src/client/Icons.tsx';
    writeFileSync(join(temp,'shortcut-react.js'),relink(js(readFileSync(join(root,'upstream/tsx-projections',shortcut),'utf8'),'Icons.tsx'),
      s=>s==='@deepseek-ai/dsh-client-ui-primitives/client'?'./original-icons.js':undefined));
    writePort('shortcut-svelte',join(root,'app/src/projected-ui',shortcut.replace(/\.tsx$/,''),'ShortcutIcon.svelte'));
    for(const [id,file] of iconTargets)writePort(id,file);
    const mount=readFileSync(new URL('./ui-test/mount.svelte.js',import.meta.url),'utf8');
    writeFileSync(join(temp,'mount.js'),compileModule(mount,{filename:'mount.svelte.js',generate:'client'}).js.code);
    copyFileSync(new URL('./tsx-projections-lookups.fixture.mjs',import.meta.url),join(temp,'compare.mjs'));
    execFileSync(process.execPath,['--conditions=browser',join(temp,'compare.mjs')],{cwd:temp,stdio:'inherit'});
  }finally{rmSync(temp,{recursive:true,force:true});}
});
