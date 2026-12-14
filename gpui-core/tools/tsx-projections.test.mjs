import './tsx-projections-slot-props.test.mjs';
import './tsx-projections-data.test.mjs';
import './tsx-projections-locale.test.mjs';
import './tsx-projections-slots.test.mjs';
import './tsx-projections-composition.test.mjs';
import './tsx-projections-graph.test.mjs';
import assert from 'node:assert/strict';
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
import {tmpdir} from 'node:os';
import {dirname,join,resolve} from 'node:path';
import test from 'node:test';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {compile,compileModule} from 'svelte/compiler';
import {projectionInputCases,tsxProjections} from './tsx-projections.mjs';
import {browserModeTypes} from './browser-libraries.mjs';

test('mixed modules retain only lexically closed declarations and mark original module initialization pending',()=>{
  const src=`
    import {type Meta, plan, external} from './external.js';
    import {look} from './unrelated.js';
    import './init.js';
    const OFFSET=3;
    export function score(x:number){return Math.max(x,OFFSET)}
    export function unsupported(){return external()}
    function Glyph({x}:{x:number}){return <svg><circle r={score(x)} /></svg>}
    export function Badge({x}:{x:number}){return <Glyph x={x}/>}
    export function Hooked({x}:{x:number}){return <div>{look(x)}</div>}
    export type Options=Meta;
  `;
  const p=tsxProjections('feature.tsx',src);
  assert.equal(p.whole,false);
  assert.deepEqual(p.components.map(c=>c.name),['Glyph','Badge']);
  assert.deepEqual(p.values.map(x=>x.name),['OFFSET','score']);
  assert.deepEqual(p.erasedImports.map(i=>i.name),['Meta','plan']);
  assert.ok(p.diagnostics.some(d=>d.includes('module initialization')));
  assert.ok(p.diagnostics.some(d=>d.startsWith('Hooked:')));
  const badge=p.components.find(c=>c.name==='Badge');
  const glyph=p.components.find(c=>c.name==='Glyph');
  assert.deepEqual(badge.links,[glyph.target]);
  assert.match(p.output.get(glyph.target),/import \{ score \} from "\.\/values.js"/);
  assert.match(p.output.get(badge.target),/from "\.\/Glyph.svelte"/);
  assert.ok(![...p.output.keys()].some(k=>k.endsWith('/index.js')));
  for(const [file,code] of p.output)if(file.endsWith('.svelte'))compile(code,{filename:file});
});

test('shadowed imports, reassigned declarations, unbound globals and unresolved children retain their diagnostics',()=>{
  const source=`
    import {number} from 'unknown';
    export function local(number){return number+1}
    function usable(){return 5}
    usable=number;
    export function Replaced(){return <div title={usable()}/>}
    export function Good(){return <span title={local(4)}/>}
    export function Broken(){return <section>{globalThing()}</section>}
    export function Spread({attrs}){return <button {...attrs}/>}
    export function UseChild({item}){return <section>{item}</section>}
  `;
  const p=tsxProjections('somewhere.tsx',source);
  assert.deepEqual(p.components.map(c=>c.name),['Good']);
  assert.deepEqual(p.values.map(c=>c.name),['local']);
  assert.ok(p.diagnostics.some(d=>d.startsWith('Replaced:')));
  assert.ok(p.diagnostics.some(d=>d.startsWith('Spread:')));
  assert.ok(p.diagnostics.some(d=>d.startsWith('UseChild:')));
});

test('source and converted local SVG children, scalar helpers and text yield the same DOM',{skip:process.platform!=='win32'},async()=>{
  const {createElement}=await import('react');
  const {renderToStaticMarkup}=await import('react-dom/server');
  const {render}=await import('svelte/server');
  const {JSDOM}=await import('jsdom');
  const ts=(await import('typescript')).default;
  const src=`
    import type {ReactNode} from 'react';
    import {clsx as join} from 'clsx';
    const base=3;
    function radius(n:number){return Math.max(n,base)}
    function Frame({label, children}:{label:string,children: ReactNode}) {
      return <svg aria-label={label} viewBox="0 0 12 12">{children}</svg>;
    }
    export function Figure(props:{label:string; n:number}){
      return <Frame {...props}><circle r={radius(props.n)} /></Frame>;
    }
    export function Caption({text}:{text?:string | boolean}) {
      return <p>One &amp; two {text}.</p>;
    }
    export function Classes({name,flag}:{name?:string;flag:boolean}){
      return <div className={join([name,0],{active:flag})}><svg className={name}/></div>;
    }
    export function Diagram({radius,color}:{radius:number;color:string}){
      return <svg role="img" aria-label={color} viewBox="0 0 20 20"><defs>
        <clipPath id="crop" clipPathUnits="userSpaceOnUse"><circle r={radius}/></clipPath>
        <radialGradient id="shade" gradientUnits="userSpaceOnUse" gradientTransform="scale(2)" spreadMethod="reflect" fx={radius}>
          <stop offset="0" stopColor={color} stopOpacity={0.5}/>
        </radialGradient>
        <mask id="mask" maskUnits="userSpaceOnUse" maskContentUnits="userSpaceOnUse"><rect width={radius}/></mask>
      </defs><g clipPath="url(#crop)" mask="url(#mask)"><circle r={radius} fill="url(#shade)"/></g></svg>;
    }
  `;
  const p=tsxProjections('fixture.tsx',src,{clsxVersion:'2.1.1'});
  const original=ts.transpileModule(src,{fileName:'fixture.tsx',compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText;
  const tmp=mkdtempSync(join(tmpdir(),'tsx-projection-'));
  try{
    symlinkSync(fileURLToPath(new URL('../node_modules',import.meta.url)),join(tmp,'node_modules'),'junction');
    writeFileSync(join(tmp,'package.json'),'{"type":"module"}');writeFileSync(join(tmp,'original.js'),original);
    for(const [file,source] of p.output){
      const path=resolve(tmp,file.replace(/\.svelte$/,'.svelte.js'));mkdirSync(dirname(path),{recursive:true});
      const code=file.endsWith('.svelte')?compile(source,{filename:file,generate:'server'}).js.code:source;
      writeFileSync(path,code.replace(/(["'])(\.\/.+?\.svelte)\1/g,'$1$2.js$1'));
    }
    const reference=await import(pathToFileURL(join(tmp,'original.js')).href);
    const dom=html=>{
      const tree=new JSDOM('<!doctype html><body>'+html+'</body>');
      try{
        function shape(el){
          return [el.localName,el.namespaceURI,Object.fromEntries([...el.attributes].map(a=>[a.name,a.value])),el.textContent,[...el.children].map(shape)];
        }
        return shape(tree.window.document.body.firstElementChild);
      }finally{tree.window.close();}
    };
    for(const [name,inputs] of [['Figure',[{label:'Light',n:1},{label:'Dark',n:8}]],['Caption',[{}, {text:false},{text:'three'}]],
      ['Classes',[{flag:false},{name:'',flag:false},{name:'tone',flag:true}]],
      ['Diagram',[{radius:0,color:'#123'},{radius:8,color:'currentColor'}]]]){
      const entry=p.components.find(c=>c.name===name);
      assert.ok(entry,name);
      const target=(await import(pathToFileURL(resolve(tmp,entry.target+'.js')).href)).default;
      for(const props of inputs){
        assert.deepEqual(dom(render(target,{props}).body),dom(renderToStaticMarkup(createElement(reference[name],props))));
      }
    }
  }finally{rmSync(tmp,{force:true,recursive:true});}
});

test('complete facades evaluate retained CSS in source order and keep unused named type imports erased',()=>{
  const path='pkg/View.tsx',css='pkg/tone.module.css';
  const source=`import {Ghost} from './type.js'; import tone from './tone.module.css';
    const seed=1;
    function value(){return seed}
    export function View(){return <div data-order={value()} className={tone.main}/>}
    type OnlyType=Ghost;`;
  const result=tsxProjections(path,source,{styles:new Set([css])});
  assert.equal(result.whole,true);
  assert.deepEqual(result.erasedImports.map(i=>i.name),['Ghost']);
  const entry=[...result.output].find(([path])=>path.endsWith('/index.js'))[1];
  assert.match(entry,/^import ".+tone.module.css";\nexport \{default as View\}/);
  assert.match([...result.output].find(([path])=>path.endsWith('/View.svelte'))[1],/import \{ value \} from ".\/values.js"/);
});

test('resolved component and scalar imports stay attached to their declared owners',()=>{
  const source=`
    import {Cell as Proven, width as initial} from 'approved';
    import {Cell as Opaque} from 'other';
    function Frame({x}){return <Proven data-x={x}/>}
    export function Row(){return <Frame x={initial}/>}
    export function Missing(){return <Opaque/>}
  `;
  const direct='app/src/ported/widgets/Cell.svelte',value='app/src/ported/widgets/values.js';
  const result=tsxProjections('shared.tsx',source,{
    resolveComponent:(_owner,module,name)=>module==='approved'&&name==='Cell'?direct:undefined,
    resolveScalar:(_owner,module,name)=>module==='approved'&&name==='width'?value:undefined,
  });
  assert.equal(result.whole,false);
  const frame=result.components.find(v=>v.name==='Frame'),row=result.components.find(v=>v.name==='Row');
  assert.deepEqual(frame.links,[direct]);assert.deepEqual(row.links,[frame.target]);
  assert.match(result.output.get(row.target),/import \{ width as initial \} from ".+values\.js"/);
  assert.ok(!result.components.some(v=>v.name==='Missing'));
});

test('call-only functions preserve callback order, mutation, errors and closed mutual calls without enabling render effects',async()=>{
  const source=`
    export function collect(items:number[], notify:(n:number)=>void) {
      const output:number[]=[];
      try {
        for(const item of items.filter(n=>n>=0)) {
          notify(item);
          if(item===0)throw new Error('stopped');
          output.push(next(item));
        }
        return output;
      } finally { notify(-1); }
    }
    function next(n:number):number{return n===1?1:previous(n-1)+1}
    function previous(n:number):number{return next(n)}
    export function Unproven({items,notify}){return <span title={collect(items,notify)}/>}
    export function Passthrough({slot}){return slot()}
    export function escape(){return import('./unported.js')}
    export function readsOriginal(){return window.location.href}
    export function indirect(){return readsOriginal()}
    export function useAppearance(api){return api()}
  `;
  const p=tsxProjections('nested.tsx',source);
  assert.equal(p.whole,false);
  assert.equal(p.components.length,0);
  assert.deepEqual(p.values.map(v=>v.name),['collect','next','previous']);
  assert.ok(p.values.every(v=>v.callOnly===true));
  for(const name of ['Passthrough','escape','readsOriginal','indirect','useAppearance'])assert.ok(p.diagnostics.some(d=>d.startsWith(name+':')));
  const ts=(await import('typescript')).default;
  const original=ts.transpileModule(source,{fileName:'nested.tsx',compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.React}}).outputText;
  const load=js=>import('data:text/javascript;base64,'+Buffer.from(js).toString('base64'));
  const converted=p.output.get(p.values[0].target);
  for(const data of [[3,2,-1,1],[9,0,2],[]]){
    const observations=[];
    for(const js of [original,converted]){
      const calls=[];
      try{observations.push({value:(await load(js)).collect(data,n=>{calls.push(n)}),calls});}
      catch(error){observations.push({message:error.message,calls});}
    }
    assert.deepEqual(observations[1],observations[0]);
  }
});

test('whole structural props keep public and private TypeScript declarations and the default Svelte entry',async()=>{
  const empty=tsxProjections('Blank.tsx','export function Blank(){return <span/>}');
  assert.equal(empty.whole,true);
  const emptyType=empty.output.get(empty.components[0].target+'.d.ts');
  assert.match(emptyType,/export \{ Blank as default \} from "\.\/index\.js"/);
  assert.match([...empty.output].find(([p])=>p.endsWith('/index.d.ts'))[1],/Blank: ProjectedComponent<\{ \[prop: string\]: never \}>/);
  const source=`
    import type {ReactNode} from 'react';
    type Size='s'|'l';
    export interface BadgeProps { readonly label?: string; readonly size: Size }
    export function Badge({label,size}:BadgeProps):ReactNode {return <span data-size={size}>{label}</span>}
  `;
  const p=tsxProjections('fixture.tsx',source),component=p.components[0];
  assert.equal(p.whole,true);
  const root=component.target.slice(0,component.target.lastIndexOf('/')+1);
  const entry=p.output.get(root+'index.d.ts');
  assert.ok(entry.includes('export interface BadgeProps'));
  assert.ok(entry.includes('type Size =')&&!entry.includes('export type Size'));
  assert.match(p.output.get(component.target+'.d.ts'),/export \{ Badge as default \} from "\.\/index\.js"/);
  const ts=(await import('typescript')).default;
  const tmp=mkdtempSync(join(tmpdir(),'tsx-props-'));
  try{
    symlinkSync(fileURLToPath(new URL('../node_modules',import.meta.url)),join(tmp,'node_modules'),'junction');
    for(const [path,data]of p.output)if(path.endsWith('.d.ts'))writeFileSync(join(tmp,path.slice(root.length)),data);
    writeFileSync(join(tmp,'consumer.ts'),`import type { ComponentProps } from 'svelte';
      import type Public from './Badge.svelte.js';
      import type { Badge } from './index.js';
      const ok:ComponentProps<typeof Badge>={size:'s'};
      const same:ComponentProps<typeof Public>=ok;
      // @ts-expect-error invalid source union member
      const invalid:ComponentProps<typeof Public>={size:'other'};
      // @ts-expect-error the source type is private
      import type {Size} from './index.js';`);
    const opts={noEmit:true,strict:true,skipLibCheck:false,types:[],target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler};
    const program=ts.createProgram([join(tmp,'consumer.ts')],opts);
    const errors=ts.getPreEmitDiagnostics(program).filter(d=>d.file && dirname(d.file.fileName)===tmp);
    assert.deepEqual(errors.map(d=>ts.flattenDiagnosticMessageText(d.messageText,'\n')),[]);
  }finally{rmSync(tmp,{recursive:true,force:true});}
  for(const text of [
    source.replace('readonly size: Size',"readonly size: import('./missing').Size"),
    source+"\ndeclare module 'elsewhere' {export interface Extra { x:string }}",
    source+"\nexport type {Other} from './other';",
  ]){
    const partial=tsxProjections('fixture.tsx',text);
    assert.equal(partial.whole,false);
    assert.ok(![...partial.output.keys()].some(k=>k.endsWith('/index.d.ts')));
  }
});

test('each generated original/port input type-checks against the published Svelte declaration',async()=>{
  const ts=(await import('typescript')).default;
  const file=fileURLToPath(new URL('./ui-test/generated-projection-cases.mjs',import.meta.url));
  const tree=ts.createSourceFile(file,readFileSync(file,'utf8'),ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const imports=new Map(tree.statements.filter(ts.isImportDeclaration).map(s=>[s.importClause.namedBindings.name.text,s.moduleSpecifier.text]));
  const matrix=tree.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]).find(d=>d.name.text==='projectionCases');
  assert.ok(matrix&&ts.isArrayLiteralExpression(matrix.initializer));
  const lines=['import type {ComponentProps} from "svelte";'];
  let count=0;
  for(const row of matrix.initializer.elements){
    const field=name=>row.properties.find(p=>p.name.text===name).initializer;
    const facade=imports.get(field('converted').text);
    assert.ok(facade);
    for(const fieldProps of field('props').properties){
      const name=fieldProps.name.expression.text,alias='View'+count++;
      lines.push('import type {'+name+' as '+alias+'} from '+JSON.stringify(facade)+';');
      for(const input of fieldProps.initializer.elements)lines.push('{const sample: ComponentProps<typeof '+alias+'> = '+input.getText(tree)+';}');
    }
  }
  assert.ok(count>0);
  const sampleFile=join(dirname(file),'virtual-projection-inputs.ts').replaceAll('\\','/');
  const opts={strict:true,exactOptionalPropertyTypes:true,skipLibCheck:false,types:[],target:ts.ScriptTarget.ESNext,
    module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,noEmit:true};
  const host=ts.createCompilerHost(opts),get=host.getSourceFile.bind(host);
  host.getSourceFile=(p,...args)=>p.replaceAll('\\','/')===sampleFile?ts.createSourceFile(p,lines.join('\n'),opts.target,true):get(p,...args);
  const program=ts.createProgram([sampleFile,browserModeTypes],opts,host);
  const errors=ts.getPreEmitDiagnostics(program).filter(d=>!d.file||!d.file.fileName.replaceAll('\\','/').includes('/node_modules/'));
  assert.deepEqual(errors.map(d=>ts.flattenDiagnosticMessageText(d.messageText,'\n')),[]);
});

test('source props yield checked, updateable inputs for each public export',async()=>{
  const source=`
    type Mode='silver'|'amber';
    interface Base {readonly title:string; readonly nested:{enabled:boolean; mode:Mode}}
    type Options=Base & {readonly description?:string; readonly sizes:readonly number[];
      requiredUndefined:undefined; empty:null; onRead?:(id:number)=>{amount:bigint; mode:Mode}};
    export function Public(props:Options){return <div title={props.title}/>}
    export function OptionalOnly({tone}:{tone?:string}){return <span className={tone}/>}
    export function NoInputs(){return <span/>}
    function Private(){return <span/>}`;
  const names=['Public','OptionalOnly','NoInputs'];
  const generated=projectionInputCases('unrelated/Fixture.tsx',source,names);
  const {default:rounds}=await import('data:text/javascript;base64,'+Buffer.from('export default '+generated).toString('base64'));
  assert.deepEqual(Object.keys(rounds),names);
  assert.deepEqual(rounds.NoInputs,[{}]);
  const [first,second,third]=rounds.Public;
  assert.notEqual(first.title,second.title);
  assert.equal(Object.hasOwn(first,'description'),false);
  assert.equal(second.description,'description-2');assert.equal(third.description,'');
  assert.equal(first.requiredUndefined,undefined);assert.ok(Object.hasOwn(first,'requiredUndefined'));
  assert.equal(first.empty,null);
  assert.equal(typeof first.nested.enabled,'boolean');
  assert.ok(['silver','amber'].includes(first.nested.mode));assert.notEqual(first.nested.mode,second.nested.mode);
  assert.deepEqual(first.sizes,[]);assert.equal(typeof second.sizes[0],'number');
  assert.equal(Object.hasOwn(first,'onRead'),false);
  assert.equal(typeof second.onRead(12).amount,'bigint');
  assert.deepEqual(rounds.OptionalOnly,[{},{tone:'tone-2'},{tone:''}]);
  // The mount harness merges updates. A later case must not retain a stale
  // top-level prop from an earlier case.
  for(const inputs of Object.values(rounds))for(let i=1;i<inputs.length;i++)
    for(const key of Object.keys(inputs[i-1]))assert.ok(Object.hasOwn(inputs[i],key),key);
  assert.throws(()=>projectionInputCases('fixture.tsx',source,['Private']),/unknown whole component/);
  assert.throws(()=>projectionInputCases('fixture.tsx',source.replace('readonly title:string','readonly title:never'),['Public']),/uninhabitable/);
});

test('keyed JSX maps require provable string keys and side-effect-free native rows',()=>{
  const wrap=body=>'export function List({items,effect}:{items:string[];effect:()=>string}){return <div>{'+body+'}</div>}';
  const cases=[
    ['[1,"1"].map(item=><p key={item}/>)','uniqueness'],
    ['["x","x"].map(item=><p key={item}/>)','uniqueness'],
    ['[1,,3].map((item,i)=><p key={i}/>)','uniqueness'],
    ['items.map((item,i)=><p key={i}/>)','uniqueness'],
    ['[1,2].map(item=><p/>)','unproven list key'],
    ['[1,2].map(item=><p key={effect()}/>)','unproven list key'],
    ['[1,2].map(item=><p key={item} title={effect()}/>)','unproven conditional or list expression'],
    ['[1,2].map(item=><p key={item} title={items[0]}/>)','unproven conditional or list expression'],
    ['[1,2].map(item=><p key={item}>{item ? <i/> : <i/>}</p>)','conditional row identity is unproven'],
    ['[1,2].map(item=>{effect();return <p key={item}/>})','requires a keyed native element'],
    ['effect() && <p/>','unproven short-circuit operand'],
    ['true && <p title={effect()}/>','unproven conditional or list expression'],
  ];
  for(const [body,reason] of cases){
    const p=tsxProjections('unrelated/List.tsx',wrap(body));
    assert.equal(p.whole,false,body);
    assert.equal(p.components.length,0,body);
    assert.ok(p.diagnostics.some(d=>d.includes(reason)),p.diagnostics.join('\n'));
  }
  const index=tsxProjections('other.tsx',wrap('["same","same"].map((item,i)=><p key={i}>{item}</p>)'));
  assert.ok(index.components.length);
  const file=index.components[0].target;
  compile(index.output.get(file),{filename:file});
});

test('keyed JSX rows preserve DOM identity, sibling order, captures and falsy React children across updates',{skip:process.platform!=='win32'},async()=>{
  const source=`
    import {clsx as join} from 'clsx';
    export function List({order,label,value}:{order:string;label:string;value:null|string|boolean|number|bigint}){
      return <section className={join([order==='empty'?'':'active',0],{[label]:value===true})}>
        <i>start</i><svg className={value===false?undefined:order==='empty'?'':'icon'} aria-label={label}>
          <defs><clipPath id="crop"><rect width={order==='empty'?1:9}/></clipPath>
            <linearGradient id="paint" gradientUnits="userSpaceOnUse"><stop offset="0" stopColor={value===true?'red':'blue'}/></linearGradient>
          </defs><circle clipPath="url(#crop)" fill="url(#paint)"/></svg>{value && <span title={label}>open</span>}
        {(order==="empty"?[]:order==="reverse"?["b","1"]:[1,"b"]).map((id,i)=>
          <p key={id} data-id={id} data-index={i}>{id}{label}{i}</p>)}
        <i>end</i></section>;
    }`;
  const p=tsxProjections('unrelated/List.tsx',source,{clsxVersion:'2.1.1'});
  assert.equal(p.whole,true,p.diagnostics.join('\n'));
  const view=p.components[0],ts=(await import('typescript')).default;
  const tmp=mkdtempSync(join(tmpdir(),'tsx-keyed-rows-'));
  try{
    symlinkSync(fileURLToPath(new URL('../node_modules',import.meta.url)),join(tmp,'node_modules'),'junction');
    writeFileSync(join(tmp,'package.json'),'{"type":"module"}');
    writeFileSync(join(tmp,'original.js'),ts.transpileModule(source,{fileName:'List.tsx',compilerOptions:{
      target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText);
    writeFileSync(join(tmp,'converted.js'),compile(p.output.get(view.target),{filename:view.target,generate:'client'}).js.code);
    const harness=readFileSync(new URL('./ui-test/mount.svelte.js',import.meta.url),'utf8');
    writeFileSync(join(tmp,'mount.js'),compileModule(harness,{filename:'mount.svelte.js',generate:'client'}).js.code);
    copyFileSync(new URL('./tsx-projections-dom.fixture.mjs',import.meta.url),join(tmp,'verify.mjs'));
    execFileSync(process.execPath,['--conditions=browser',join(tmp,'verify.mjs')],{cwd:tmp,stdio:'inherit'});
  }finally{rmSync(tmp,{recursive:true,force:true});}
});

test('class composition uses verified package exports in source order with closed data arguments',()=>{
  const path='nested/View.tsx',styles=new Set(['nested/first.module.css','nested/second.module.css']);
  const src=`import first from './first.module.css';
    import {clsx as merge} from 'clsx';
    import second from './second.module.css';
    export function View({flag,caption}:{flag:boolean;caption?:string}){
      return <span className={merge(second.base,[caption,0],{[first.bold]:flag,flag})}/>;
    }`;
  const result=tsxProjections(path,src,{styles,clsxVersion:'2.1.1'});
  assert.equal(tsxProjections(path,src,{styles,clsxVersion:'2.0.0'}).whole,false);
  assert.equal(result.whole,true,result.diagnostics.join('\n'));
  const component=result.components[0],code=result.output.get(component.target);
  assert.ok(code.indexOf('first.module.css')<code.indexOf('clsx as merge'));
  assert.ok(code.indexOf('clsx as merge')<code.indexOf('second.module.css'));
  const facade=[...result.output].find(([p])=>p.endsWith('/index.js'))[1];
  assert.ok(facade.indexOf('first.module.css')<facade.indexOf('import "clsx"'));
  assert.ok(facade.indexOf('import "clsx"')<facade.indexOf('second.module.css'));
  for(const mode of ['client','server'])compile(code,{filename:component.target,generate:mode});
  for(const text of [
    src.replace("from 'clsx'","from 'unknown'"),
    src.replace('clsx as merge','other as merge'),
    src.replace('caption?:string','caption?:Record<string,boolean>'),
    src.replace('second.base,[caption,0]','{get base(){return caption}},[caption,0]'),
    src.replace('{flag,caption}:','{flag,caption,merge}:').replace('flag:boolean;','merge:()=>string;flag:boolean;'),
  ]){
    const rejected=tsxProjections(path,text,{styles,clsxVersion:'2.1.1'});
    assert.equal(rejected.whole,false);
    assert.equal(rejected.components.length,0);
  }
});
