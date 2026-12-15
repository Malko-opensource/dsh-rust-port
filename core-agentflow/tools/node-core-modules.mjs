import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {binding,preloadChecker} from './electron-forwarding-shape.mjs';
import {augmentedOrigins} from './native-module-facades.mjs';
import {compileRenderedText,connectRenderedCalls,renderedCandidate,renderedSupport} from './node-core-rendered.mjs';
import {renderedSignatures,unsupportedRender} from './node-core-rendered-types.mjs';
import {compileNodeBufferModule,bufferDecodeSupport,bufferType} from './node-core-buffers.mjs';
import {canProbeFrozen} from './node-core-frozen-parity.mjs';
import {compileFrozen,frozenSupport} from './node-core-frozen.mjs';
import {frozenTypeGraph,outsideFrozen} from './node-core-frozen-types.mjs';
import {compileCollections,collectionSupport,collectionReexports,attachCollections} from './node-core-collections.mjs';
import {compileResourceModule,connectResourceReads,resourceSupport} from './node-core-resources.mjs';
import {compileNodeHashModule,nodeCoreSupport,outsideHashBody} from './node-core-hashes.mjs';

function parsed(path,bytes){
  if(!bytes)return;
  const result=ts.parseConfigFileTextToJson(path,bytes.toString());
  return !result.error&&result.config;
}
function hostProjects(build,hostSolution,tracked){
  const basePath='tsconfig.base.json',solutionPath='tsconfig.host.json',base=parsed(basePath,build.get(basePath)),solution=parsed(solutionPath,hostSolution);
  if(!base||!solution)return ()=>undefined;
  checkBlob(tracked,basePath,build.get(basePath));checkBlob(tracked,solutionPath,hostSolution);
  const o=base.compilerOptions;
  if(base.extends||base.files||base.include||base.exclude||o?.module?.toLowerCase()!=='esnext'||o.target?.toLowerCase()!=='es2024'||
    o.moduleResolution?.toLowerCase()!=='bundler'||o.verbatimModuleSyntax!==false||o.rewriteRelativeImportExtensions!==true||
    o.allowImportingTsExtensions!==true||o.strict!==true||o.declaration!==true||o.noEmit||o.emitDeclarationOnly||o.plugins?.length||!Array.isArray(solution.references))return ()=>undefined;
  const roots=new Set(solution.references.map(r=>posix.normalize(r.path))),validated=new Map();
  // Split browser/host packages reference an explicit host config. Its
  // include/exclude subset is checked per source as well as against the
  // declaration emitted by that exact upstream TypeScript project.
  function listed(pattern,path){
    if(pattern.endsWith('/*.ts'))return posix.dirname(path)===pattern.slice(0,-5)&&path.endsWith('.ts');
    return path===pattern||path.startsWith(pattern+'/');
  }
  return (path,explicit=false)=>{
    const i=path.lastIndexOf('/src/');if(i<0)return;const dir=path.slice(0,i);
    const isSplit=explicit&&roots.has(dir+'/tsconfig.host.json');
    const config=dir+(isSplit?'/tsconfig.host.json':'/tsconfig.json');
    if(!isSplit&&!roots.has(dir))return;
    let entry=validated.get(config);
    if(!entry){
      const raw=build.get(config),pkg=parsed(config,raw);
      if(!pkg||!pkg.extends||posix.join(dir,pkg.extends)!==basePath||pkg.files||
        !Array.isArray(pkg.include)||!pkg.include.length||pkg.compilerOptions?.rootDir!=='src'||pkg.compilerOptions?.outDir!=='lib/types'||
        Object.keys(pkg.compilerOptions).some(k=>!['rootDir','outDir','tsBuildInfoFile'].includes(k)))return;
      if(isSplit){
        if(pkg.exclude&&!Array.isArray(pkg.exclude)||![...pkg.include,...pkg.exclude??[]].every(s=>/^src(?:\/[\w-]+)*(?:\/\*\.ts)?$/.test(s)))return;
      }else if(pkg.exclude||pkg.include.length!==1||pkg.include[0]!=='src')return;
      checkBlob(tracked,config,raw);
      entry={include:pkg.include,exclude:pkg.exclude??[],env:{options:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,verbatimModuleSyntax:false,
        rewriteRelativeImportExtensions:true,allowImportingTsExtensions:true},inputs:[solutionPath,basePath,config]}};
      validated.set(config,entry);
    }
    const relative=path.slice(dir.length+1);
    if(entry.include.some(s=>listed(s,relative))&&!entry.exclude.some(s=>listed(s,relative)))return entry.env;
  };
}
const cryptoSpecifier=/["']node:crypto["']/;
// Bare package names, escaped URLs, query/hash text and backslashes cannot
// be resolved merely by joining source file paths.
const relativeFile=spec=>/^(?:\.\.?\/)[\w./-]+$/.test(spec);
function checkBlob(tracked,path,bytes){
  if(!tracked)return;
  const b=Buffer.from(bytes),blob=createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
  if(tracked.get(path)?.blob!==blob)throw Error('Changed original Node core input '+path);
}
function lower(tree,checker){
  try{return compileNodeHashModule(tree,checker);}
  catch(e){if(e!==outsideHashBody)throw e;}
}
function hashImports(tree){
  return tree.statements.filter(s=>ts.isImportDeclaration(s)&&s.moduleSpecifier.text==='node:crypto');
}
function emitted(path,file,options){
  const bytes=ts.transpileModule(file.text,{compilerOptions:options,fileName:path,reportDiagnostics:true});
  if(bytes.diagnostics?.some(d=>d.category===ts.DiagnosticCategory.Error))return;
  const tree=ts.createSourceFile(path.replace(/\.ts$/,'.js'),bytes.outputText,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  return !tree.parseDiagnostics.length&&tree;
}

function artifact(path,env,raw,proof,tracked){
  const row=proof.get(path);
  if(!row||row.project!==env.inputs.at(-1)||typeof row.declaration!=='string')return;
  const bytes=Buffer.from(raw),blob=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
  if(row.sourceBlob!==blob||tracked&&tracked.get(row.project)?.blob!==row.configBlob)return;
  return {project:row.project,configBlob:row.configBlob,sourceBlob:blob,
    declarationHash:createHash('sha256').update(row.declaration).digest('hex')};
}
function matchesPublicSurface(declaration,module){
  const dts=ts.createSourceFile('public.d.ts',declaration,ts.ScriptTarget.Latest,true);
  if(dts.parseDiagnostics.length)return false;
  const funcs=new Map(module.functions.filter(f=>f.exported).map(f=>[f.name,f]));
  const constants=new Map(module.constants.map(c=>[c.name,c.type]));
  const domain=t=>t?.kind===ts.SyntaxKind.StringKeyword?'string':t?.kind===ts.SyntaxKind.NumberKeyword?'number':
    bufferType(t);
  for(const st of dts.statements){
    if(!st.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)||st.modifiers.some(m=>![ts.SyntaxKind.DeclareKeyword,ts.SyntaxKind.ExportKeyword].includes(m.kind)))return false;
    if(ts.isFunctionDeclaration(st)){
      const fn=funcs.get(st.name?.text);
      if(!fn||st.typeParameters||st.asteriskToken||fn.type!==domain(st.type)||fn.params.length!==st.parameters.length||
        st.parameters.some((p,i)=>p.name?.text!==fn.params[i].name||p.modifiers||p.initializer||p.questionToken||p.dotDotDotToken||domain(p.type)!==fn.params[i].type))return false;
      funcs.delete(fn.name);
    }else if(ts.isVariableStatement(st)&&(st.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const){
      for(const item of st.declarationList.declarations){
        const actual=item.initializer&&(ts.isStringLiteralLike(item.initializer)?'string':ts.isNumericLiteral(item.initializer)?'number':undefined);
        if(!constants.has(item.name?.text)||(domain(item.type)??actual)!==constants.get(item.name.text))return false;
        constants.delete(item.name.text);
      }
    }else return false;
  }
  return !funcs.size&&!constants.size;
}

// Retain calls in the project-emitted JS, resolving each identifier back to its own
// named relative import. Restrict to explicit .ts paths; no package alias or
// guessed source/output resolution participates in whole-module certification.
function uses(path,tree,entries,checker){
  const imports=new Map(),rows=[];
  for(const st of tree.statements){
    if(ts.isExportDeclaration(st)&&ts.isStringLiteral(st.moduleSpecifier??st)&&relativeFile(st.moduleSpecifier.text)&&st.moduleSpecifier.text.endsWith('.js')){
      const target=posix.join(posix.dirname(path),st.moduleSpecifier.text.slice(0,-3)+'.ts'),module=entries.get(target);
      if(module?.frozen&&st.exportClause&&ts.isNamedExports(st.exportClause)){
        for(const item of st.exportClause.elements)if((item.propertyName??item.name).text===module.frozen.name)
          rows.push({owner:path,path:target,export:module.frozen.name,local:item.name.text,specifier:st.moduleSpecifier.text,emittedStart:item.getStart(tree),emittedEnd:item.end,kind:'class-reexport'});
      }
      if(module?.collections)rows.push(...collectionReexports(st,tree,path,module).map(r=>({...r,path:target})));
    }
    if(!ts.isImportDeclaration(st)||st.attributes)continue;
    const spec=st.moduleSpecifier.text;
    if(!relativeFile(spec)||!spec.endsWith('.js'))continue;
    const dest=posix.join(posix.dirname(path),spec.slice(0,-3)+'.ts'),module=entries.get(dest),b=st.importClause?.namedBindings;
    if(!module||!b||!ts.isNamedImports(b))continue;
    for(const a of b.elements){const name=(a.propertyName??a.name).text;
      if(module.resources?.some(v=>v.name===name)||module.functions.some(f=>f.exported&&f.name===name))imports.set(a,{path:dest,export:name,local:a.name.text,specifier:spec});}
  }
  if(!imports.size)return rows;
  function visit(n){
    if(ts.isPropertyAssignment(n)&&ts.isIdentifier(n.initializer)){
      const hit=imports.get(binding(n.initializer,checker));
      if(hit&&entries.get(hit.path).resources)rows.push({...hit,owner:path,emittedStart:n.initializer.getStart(tree),emittedEnd:n.initializer.end,property:n.name.getText(tree)});
    }
    if(ts.isCallExpression(n)&&ts.isIdentifier(n.expression)){
      const hit=imports.get(binding(n.expression,checker));
      if(hit){
        const module=entries.get(hit.path);
        if(module.resources)return ts.forEachChild(n,visit);
        if(module.builtins&&(n.arguments.length!==1||n.arguments.some(ts.isSpreadElement)))return ts.forEachChild(n,visit);
        if(module.rendered){
          const args=module.rendered.params,required=args.filter(p=>p.type!=='optional-string').length;
          if(n.arguments.length<required||n.arguments.length>args.length||n.arguments.some(ts.isSpreadElement))return ts.forEachChild(n,visit);
        }
        rows.push({...hit,owner:path,emittedStart:n.getStart(tree),emittedEnd:n.end,arity:n.arguments.length,...(module.rendered?{arguments:n.arguments.map(a=>[a.getStart(tree),a.end])}:{})});
      }
    }
    ts.forEachChild(n,visit);
  }
  visit(tree);return rows;
}
function referencesTarget(path,raw,names){
  if(![...names].some(n=>raw.includes(n)))return false;
  return /\.tsx?$/.test(path)&&!path.endsWith('.d.ts');
}
export function nodeCoreModules(sources,{candidates=sources,eligible=candidates,tracked,packages=new Map(),buildInputs=new Map(),hostSolution,hostDeclarations=[],publicTypeModules}={}){
  const cache=new Map(),source=p=>{if(!cache.has(p))cache.set(p,ts.createSourceFile(p,sources.get(p).toString(),ts.ScriptTarget.Latest,true));return cache.get(p);};
  const proof=new Map(hostDeclarations.map(r=>[r.path,r]));
  const project=hostProjects(buildInputs,hostSolution,tracked),originals=new Map(),buffers=new Set(),renderers=new Set(),resources=new Set(),collections=new Set(),frozen=new Set();
  for(const path of candidates.keys()){
    const bytes=sources.get(path);if(!eligible.has(path)||bytes===undefined)continue;
    const text=bytes.toString();
    if(cryptoSpecifier.test(text)&&hashImports(source(path)).length)originals.set(path,source(path));
    else if(text.includes('Buffer')&&text.includes('base64')){
      const tree=source(path);
      if(tree.statements.length&&tree.statements.every(ts.isFunctionDeclaration)){originals.set(path,tree);buffers.add(path);}
    }else if(publicTypeModules&&text.includes('Object.freeze(')&&source(path).statements.every(s=>ts.isClassDeclaration(s)||ts.isImportDeclaration(s))){
      frozen.add(path);originals.set(path,source(path));
    }else if(text.includes('ReadonlySet')&&text.includes('new Set')&&text.includes('readonly')&&source(path).statements.every(ts.isVariableStatement)){
      collections.add(path);originals.set(path,source(path));
    }else if(text.includes('node:url')&&text.includes('import.meta.url')&&text.includes('fileURLToPath')){
      resources.add(path);originals.set(path,source(path));
    }else if(publicTypeModules&&text.includes('JSON.stringify')&&renderedCandidate(source(path))){
      originals.set(path,source(path));renderers.add(path);
    }
  }
  const frozenTypes=frozen.size&&frozenTypeGraph(sources,hostDeclarations,publicTypeModules);
  const signatures=renderers.size&&renderedSignatures(hostDeclarations,renderers,publicTypeModules);
  const blocked=augmentedOrigins(sources,packages,source),checker=preloadChecker(originals),compiled=new Map();
  for(const [path,tree]of originals){
    const buffer=buffers.has(path),render=renderers.has(path),resource=resources.has(path),collection=collections.has(path),isFrozen=frozen.has(path),env=project(path,buffer||render||resource||collection||isFrozen);if(!env||blocked.has(path))continue;
    let row;
    if(isFrozen){try{row=compileFrozen(tree,checker,proof.get(path)?.declaration,frozenTypes);}catch(e){if(e!==outsideFrozen)throw e;}}
    else if(collection)row=compileCollections(tree,proof.get(path)?.declaration);
    else if(resource)row=compileResourceModule(tree,checker,proof.get(path)?.declaration);
    else if(render){
      try{row=compileRenderedText(tree,checker,signatures(path,renderedCandidate(tree)));}
      catch(e){if(e!==unsupportedRender)throw e;}
    }else row=buffer?compileNodeBufferModule(tree,checker):lower(tree,checker);
    if(!row)continue;
    const js=emitted(path,tree,env.options);if(!js||hashImports(js).length!==hashImports(tree).length||render&&js.statements.some(ts.isImportDeclaration))continue;
    const ownerProof=artifact(path,env,sources.get(path),proof,tracked);
    if(!ownerProof||!render&&!resource&&!collection&&!isFrozen&&!matchesPublicSurface(proof.get(path).declaration,row))continue;
    if(render){
      const origins=[row.rendered.result,...row.rendered.params.filter(p=>p.owner).map(p=>p.owner)];
      if(origins.some(o=>!sources.has(o.path)||tracked&&tracked.get(o.path)?.blob!==o.blob))continue;
      for(const o of origins){
        const bytes=Buffer.from(sources.get(o.path));
        if(createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex')!==o.blob)throw Error('Changed rendered type input '+o.path);
      }
    }
    checkBlob(tracked,path,sources.get(path));compiled.set(path,{...row,...(isFrozen?{dependencies:[]}:collection?{dependencies:[],collectionDeclaration:proof.get(path).declaration}:buffer?{builtins:['Buffer'],dependencies:[]}:render?{dependencies:[]}:resource?{dependencies:['node:url'],resourceDeclaration:proof.get(path).declaration}:{dependencies:['node:crypto']}),compilerInputs:env.inputs,hostDeclaration:ownerProof,consumers:[]});
  }
  const names=new Set([...compiled.keys()].map(path=>posix.basename(path))),consumers=new Map(),consumerProofs=new Map();
  for(const path of eligible.keys()){
    if(!sources.has(path)||!referencesTarget(path,sources.get(path),names))continue;
    const tree=source(path);if(tree.parseDiagnostics.length||!tree.statements.some(s=>(ts.isImportDeclaration(s)||ts.isExportDeclaration(s)&&s.moduleSpecifier)&&
      relativeFile(s.moduleSpecifier.text)&&compiled.has(posix.join(posix.dirname(path),s.moduleSpecifier.text))))continue;
    const split=tree.statements.some(s=>ts.isImportDeclaration(s)&&relativeFile(s.moduleSpecifier.text)&&(buffers.has(posix.join(posix.dirname(path),s.moduleSpecifier.text))||renderers.has(posix.join(posix.dirname(path),s.moduleSpecifier.text))||resources.has(posix.join(posix.dirname(path),s.moduleSpecifier.text))));
    const env=project(path,split);if(!env)continue;
    const actual=artifact(path,env,sources.get(path),proof,tracked);if(!actual)continue;
    const js=emitted(path,tree,env.options);if(js){consumers.set(path,js);consumerProofs.set(path,actual);}
  }
  const jsChecker=preloadChecker(new Map([...consumers.values()].map(t=>[t.fileName,t])));
  for(const [path,tree]of consumers){
    const sites=uses(path,tree,compiled,jsChecker);
    if(sites.length)checkBlob(tracked,path,sources.get(path));
    for(const {path:target,...record}of sites){
      const module=compiled.get(target),hostDeclaration=consumerProofs.get(path);
      if(hostDeclaration.project===module.hostDeclaration.project)module.consumers.push({...record,hostDeclaration});
    }
  }
  const modules=new Map();
  for(const [path,row]of compiled){
    if(row.functions.some(f=>f.exported&&!row.consumers.some(s=>s.export===f.name)))continue;
    if(row.frozen){
      if(!row.consumers.length||!row.frozen.params.every(p=>canProbeFrozen(p.type)))continue;
      for(const [i,edge]of row.consumers.entries()){
        edge.symbol='import_'+i+'_'+edge.emittedStart;
        row.rust+='pub fn '+edge.symbol+'(realm:&Realm)->C_'+row.frozen.name+' { realm.load() }\n';
      }
    }
    if(row.collections){
      if(row.collections.some(v=>!row.consumers.some(s=>s.export===v.name)))continue;
      attachCollections(row);
    }
    if(row.resources){
      if(row.resources.some(v=>!row.consumers.some(s=>s.export===v.name)))continue;
      connectResourceReads(row);
    }
    if(row.rendered)connectRenderedCalls(row);
    modules.set(path,row);
  }
  const inputs=[...new Set([...modules].flatMap(([path,row])=>[path,...row.compilerInputs,...row.frozen?.inputs??[],...(row.rendered?[row.rendered.result.path,...row.rendered.params.filter(p=>p.owner).map(p=>p.owner.path)]:[]),...row.consumers.flatMap(c=>[c.owner,c.hostDeclaration.project])]))].sort();
  const frozenCount=[...modules.values()].filter(m=>m.frozen).length;
  const collectionCount=[...modules.values()].filter(m=>m.collections).length;
  const resourceCount=[...modules.values()].filter(m=>m.resources).length;
  const bufferCount=[...modules.values()].filter(m=>m.builtins).length;
  const renderedCount=[...modules.values()].filter(m=>m.rendered).length;
  return {modules,inputs,support:nodeCoreSupport+(bufferCount?bufferDecodeSupport:'')+(renderedCount?renderedSupport:'')+(resourceCount?resourceSupport:'')+(collectionCount?collectionSupport:'')+(frozenCount?frozenSupport:''),coverage:{candidates:[...candidates.keys()].length,cryptoImports:originals.size-buffers.size-renderers.size-resources.size-collections.size-frozen.size,...(frozenCount?{frozenClasses:frozenCount}:{}),...(collectionCount?{collectionModules:collectionCount,collectionReexports:[...modules.values()].filter(m=>m.collections).reduce((n,r)=>n+r.consumers.length,0)}:{}),...(resourceCount?{resourceModules:resourceCount,resourceReads:[...modules.values()].filter(m=>m.resources).reduce((n,r)=>n+r.consumers.length,0)}:{}),...(renderedCount?{structuredTextModules:renderedCount}:{}),
    ...(bufferCount?{bufferModules:bufferCount}:{}),
    whole:modules.size,functions:[...modules.values()].reduce((n,r)=>n+r.functions.filter(f=>f.exported).length,0),
    callSites:[...modules.values()].filter(r=>!r.resources&&!r.collections&&!r.frozen).reduce((n,r)=>n+r.consumers.length,0)}};
}
