import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {parse as parseSvelte} from 'svelte/compiler';
import {clientModules,clientResolver} from './client-modules.mjs';
import {controlComponent,controlIndex,controlPublicExports,controlSources} from './control-components.mjs';
import {presentationComponent} from './presentation-component.mjs';
import {productIcons,iconPath} from './product-icons.mjs';
import {styleDependencies} from './style-modules.mjs';
import {svgComponent} from './svg-component.mjs';
import {firstPassTimedButtons} from './tsx-projections-timed-buttons.mjs';
import {projectViewGraph} from './tsx-projections-graph.mjs';

const ported='app/src/ported/';
const controlRuntimeTarget='app/src/primitives/control-dom.js';
const digest=raw=>createHash('sha1').update('blob '+Buffer.byteLength(raw)+'\0').update(raw).digest('hex');

function sourceMap(data,tracked) {
  const checked=new Set();
  return {
    has:path=>data.has(path)&&tracked.has(path),
    get(path){
      const value=data.get(path);
      if(value===undefined)return;
      if(!checked.has(path)){
        if(tracked.get(path)?.blob!==digest(value))throw Error('First-pass pinned source mismatch: '+path);
        checked.add(path);
      }
      return value;
    }
  };
}

// Read dependencies from emitted import declarations. Svelte markup and string
// contents cannot add an owner to the output merely by mentioning a pathname.
function imports(target,code){
  if(target.endsWith('.svelte')){
    const tree=parseSvelte(code.toString(),{modern:true});
    return [...(tree.instance?.content.body??[]),...(tree.module?.content.body??[])]
      .filter(n=>['ImportDeclaration','ExportNamedDeclaration','ExportAllDeclaration'].includes(n.type)&&n.source)
      .map(n=>n.source.value);
  }
  if(!/\.[cm]?[jt]s$/.test(target))return [];
  const statements=ts.createSourceFile(target,code.toString(),ts.ScriptTarget.Latest).statements;
  return statements.filter(n=>(ts.isImportDeclaration(n)||ts.isExportDeclaration(n))&&n.moduleSpecifier)
    .map(n=>n.moduleSpecifier.text);
}

// Generate from the current run's pinned sources. Existing product artifacts
// are neither lookup evidence nor output inputs.
export function firstPassViews({records,sources,styleFiles=new Map(),packages=new Map(),paths={},libraries,
                                svelte=[],initial=new Map(),presentation,controlRuntime}){
  const tracked=new Map(records.map(row=>[row.path,row]));
  const original=sourceMap(sources,tracked),resources=sourceMap(styleFiles,tracked);
  const targets=new Map(),rows=new Map(),knownViews=new Map(),completeModules=new Map(),passive=new Set();
  const support=new Map(),styles=new Set(),pending=new Map();
  for(const row of records)if(row.track==='ui'&&row.path.endsWith('.tsx')&&original.has(row.path))
    pending.set(row.path,original.get(row.path));
  if(!pending.size)return rows;

  function register(path,name,target){
    let symbols=knownViews.get(path);
    if(!symbols)knownViews.set(path,symbols=new Map());
    symbols.set(name,target);
  }
  function add(path,files,{components=[],values=[],whole=false,diagnostics=[],renderParts=[]}={}){
    const categories=[];
    if(components.length||renderParts.length)categories.push('svelte');
    if(values.length)categories.push('browser-js');
    for(const [target,code] of files){
      if(targets.has(target))throw Error('Conflicting first-pass view output '+target);
      targets.set(target,code);
    }
    rows.set(path,{files:new Map(files),categories,diagnostics,components,values,whole,renderParts});
    pending.delete(path);
  }

  for(const path of styleFiles.keys()){
    if(!path.endsWith('.css'))continue;
    const data=resources.get(path),deps=styleDependencies(path,data.toString(),resources);
    if(!deps||deps.some(p=>p.endsWith('.css')))continue;
    styles.add(path);
    support.set(ported+path,{code:data,dependencies:deps.map(dep=>ported+dep)});
    for(const dep of deps)support.set(ported+dep,{code:resources.get(dep),dependencies:[]});
  }
  if(controlRuntime){
    // This is the checked-in compiler runtime shared by the generated controls.
    // It is a dependency of those views and does not count as TSX source output.
    const js=ts.createSourceFile(controlRuntimeTarget,controlRuntime.toString(),ts.ScriptTarget.Latest,true);
    const publicFunctions=new Set(js.statements.filter(s=>ts.isFunctionDeclaration(s)&&s.name&&
      s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)).map(s=>s.name.text));
    const api=['controlAction','controlAutofocus','controlRef','controlledEdit','initialCheckboxDefault','nativeControlProps'];
    if(js.parseDiagnostics.length||imports(controlRuntimeTarget,controlRuntime).some(spec=>spec!=='svelte')||
       !api.every(name=>publicFunctions.has(name)))throw Error('Invalid first-pass control runtime');
    support.set(controlRuntimeTarget,{code:controlRuntime,dependencies:[]});
  }
  if(presentation)support.set(presentation.target,{code:presentation.declaration,dependencies:[]});
  for(const seed of svelte){
    if(!pending.has(seed.path))continue;
    if(tracked.get(seed.path).blob!==seed.gitBlob)throw Error('Unpinned first-pass SVG owner '+seed.path);
    const view=svgComponent(seed.path,pending.get(seed.path).toString());
    if(initial.get(seed.target)?.toString()!==view.code)throw Error('Initial SVG differs from source: '+seed.path);
    add(seed.path,new Map([[seed.target,view.code]]),{components:[view.name]});
    register(seed.path,view.name,seed.target);
  }

  const icons=new Set();
  if(pending.has(iconPath)){
    const family=productIcons(pending.get(iconPath).toString(),tracked.get(iconPath).blob);
    const typed=imports(family.index,family.output.get(family.index)).filter(spec=>spec.endsWith('.ts'));
    const depPaths=typed.map(spec=>posix.join(posix.dirname(iconPath),spec));
    // The generated icon barrel's artwork and public props must also exist in
    // the snapshot. Validate their TS bodies against the normal client checker.
    const candidates=new Map(depPaths.filter(p=>original.has(p)).map(p=>[p,original.get(p)]));
    const retained=clientModules(candidates,packages,candidates.keys(),paths,libraries);
    if(depPaths.every(p=>retained.some(r=>r.path===p&&!Object.keys(r.links).length))){
      for(const dep of depPaths)support.set(ported+dep,{code:original.get(dep),dependencies:[]});
      add(iconPath,family.output,{components:family.icons.map(i=>i.name)});
      completeModules.set(iconPath,family.index);
      for(const i of family.icons){register(iconPath,i.name,i.target);icons.add(i.name);passive.add(i.target);}
    }
  }

  const resolveUi=clientResolver(original,packages,paths);
  function resolvePath(from,spec){
    const found=resolveUi(spec,from);
    if(found||!spec.startsWith('.'))return found;
    const base=posix.join(posix.dirname(from),spec);
    return [base,base.replace(/\.js$/i,'.tsx'),base+'.tsx',base+'/index.tsx'].find(p=>original.has(p));
  }
  // A component is a direct public icon binding only when the original barrel
  // forwards this exact export and no explicit export shadows the star.
  if(original.has(controlIndex)){
    const text=original.get(controlIndex).toString();
    const exported=controlPublicExports(text);
    const tree=ts.createSourceFile(controlIndex,text,ts.ScriptTarget.Latest,true);
    const stars=tree.statements.filter(s=>ts.isExportDeclaration(s)&&!s.isTypeOnly&&!s.exportClause);
    if(stars.length===1&&resolvePath(controlIndex,stars[0].moduleSpecifier.text)===iconPath){
      const explicit=new Set();
      for(const s of tree.statements){
        if(s.name)explicit.add(s.name.text);
        if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations)explicit.add(d.name.getText(tree));
        if(ts.isExportDeclaration(s))for(const e of s.exportClause?.elements??[])explicit.add(e.name.text);
      }
      for(const [name,target] of knownViews.get(iconPath)??[])if(!explicit.has(name))register(controlIndex,name,target);
    }
    const controls=new Map();
    for(const [path] of controlSources){
      if(!pending.has(path))continue;
      const raw=pending.get(path).toString();
      let result;
      try{result=controlComponent(path,raw,styles,icons,exported.owners);}
      catch(e){if(e.message.startsWith('Unsupported control component '))continue;throw e;}
      const specs=imports(result.target,result.code);
      if(specs.includes('clsx')&&libraries?.pin('clsx',path)?.version!=='2.1.1')continue;
      if(!controlRuntime && specs.some(s=>s.startsWith('.')&&posix.join(posix.dirname(result.target),s)===controlRuntimeTarget))continue;
      controls.set(path,result);
    }
    for(let prior=-1;prior!==controls.size;){
      prior=controls.size;
      for(const [path,r] of controls){
        if(!r.dependencies.every(dep=>styles.has(dep)||rows.has(dep)))continue;
        add(path,new Map([[r.target,r.code]]),{components:[r.name]});register(path,r.name,r.target);
        for(const [name,owner] of exported.owners)if(owner===path)register(controlIndex,name,r.target);
        controls.delete(path);
      }
    }
  }
  for(const [path,raw] of pending){
    let view;
    try{view=presentationComponent(path,raw.toString(),styles);}
    catch(e){if(e.message==='component requires another presentation rule')continue;throw e;}
    const target=ported+path.replace(/\.tsx$/,'.svelte');
    add(path,new Map([[target,view.code]]),{components:[view.name]});register(path,view.name,target);
  }
  const available={has:path=>targets.has(path)||support.has(path),get:path=>targets.get(path)??support.get(path)?.code};
  const result=projectViewGraph(pending,{sources:original,output:available,knownViews,resolvePath,completeModules,
    passiveComponents:passive,packages,slotOutlets:{},renderParts:true,
    optionsFor:path=>({styles,includePrivateCalls:true,clsxVersion:libraries?.pin('clsx',path)?.version,reactNodeTypes:presentation?.target})});
  for(const [path,r] of result){
    const owned=firstPassTimedButtons(path,original.get(path),r.diagnostics,{sources:original,styles,resolvePath});
    const files=new Map(r.output),components=r.components.map(c=>c.name);
    for(const [name,{target,code}] of owned){
      if(files.has(target))throw Error('Conflicting timed button '+target);
      files.set(target,code);components.push(name);
    }
    const diagnostics=r.diagnostics.filter(d=>!owned.has(d.split(':')[0]));
    add(path,files,{components,values:r.values.map(v=>v.name),whole:r.whole,diagnostics,renderParts:r.renderParts});
  }

  // Attribute original assets and type support only to rows that actually
  // import them. A helper row cannot become "emitted" through a CSS file.
  for(const row of rows.values()){
    const deps=new Set();
    for(const [path,code] of row.files)for(const spec of imports(path,code)){
      if(!spec.startsWith('.'))continue;
      const target=posix.join(posix.dirname(path),spec);
      if(support.has(target))deps.add(target);
      else if(path.endsWith('.d.ts')&&support.has(target.replace(/\.js$/,'.d.ts')))deps.add(target.replace(/\.js$/,'.d.ts'));
      else if(!targets.has(target))throw Error('Missing first-pass view dependency '+target+' from '+path);
    }
    for(const path of deps){
      const entry=support.get(path);
      row.files.set(path,entry.code);
      for(const dep of entry.dependencies)deps.add(dep);
    }
  }
  return rows;
}
