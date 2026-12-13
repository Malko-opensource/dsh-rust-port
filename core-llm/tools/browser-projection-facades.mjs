import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {browserDeclarations,browserModule} from './browser-declarations.mjs';
import {clientValueSource} from './client-values.mjs';
import {linkClientSource} from './client-modules.mjs';

const skip=Symbol('unsupported projection facade');
const need=value=>{if(!value)throw skip;return value;};
const normalName=name=>typeof name==='string' && /^[A-Za-z_$][A-Za-z0-9_$]*$/.test(name) && name!=='default';
const targetOf=path=>'app/src/client-modules/'+path.replace(/\.ts$/,'.js');
const jsTree=(path,source)=>ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
const ef=s=>s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
const appTarget=t=>typeof t==='string' && t.startsWith('app/src/') && posix.normalize(t)===t &&
  !/[?#\\]/.test(t) && t.endsWith('.js');
const declarations=(s)=>ts.isFunctionDeclaration(s)||ts.isClassDeclaration(s)?[s.name].filter(Boolean):
  ts.isVariableStatement(s)?s.declarationList.declarations.map(d=>d.name):[];
function relative(from,to) {
  const spec=posix.relative(posix.dirname(from),to);
  return spec.startsWith('.')?spec:'./'+spec;
}
function relImport(target,spec) {
  return /^\.{1,2}\//.test(spec) && posix.normalize(posix.join(posix.dirname(target),spec));
}
function freshBytes(row,raw) {
  if(!row.gitBlob)return;
  const bytes=Buffer.from(raw);
  const hash=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
  if(hash!==row.gitBlob)throw Error('Stale browser projection facade source: '+row.path);
}
function parseSource(path,raw) {
  const original=ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
  need(ts.isExternalModule(original) && !original.parseDiagnostics.length && !original.isDeclarationFile);
  const emitted=clientValueSource(original.text), file=jsTree('projection-owner.js',emitted);
  need(!file.parseDiagnostics.length && ts.isExternalModule(file));
  return {original,emitted,file};
}

function exportsAndLocals(file) {
  const locals=new Map(),pub=new Map(),imports=new Map();
  function put(map,key,val){need(!map.has(key));map.set(key,val);}
  for(const s of file.statements) {
    if(ts.isImportDeclaration(s)) {
      const n=s.importClause?.namedBindings;
      if(!s.attributes && n && ts.isNamedImports(n))for(const e of n.elements)
        put(imports,e.name.text,{node:e,spec:s.moduleSpecifier.text,name:(e.propertyName??e.name).text});
    }
    for(const n of declarations(s)) if(ts.isIdentifier(n)) {
      put(locals,n.text,s);
      if(ef(s) && !s.modifiers.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword))put(pub,n.text,n.text);
    }
    if(ts.isExportDeclaration(s) && s.exportClause && ts.isNamedExports(s.exportClause))
      for(const e of s.exportClause.elements)
        put(pub,e.name.text,s.moduleSpecifier?null:(e.propertyName??e.name).text);
    if(ts.isExportDeclaration(s) && s.exportClause && ts.isNamespaceExport(s.exportClause))put(pub,s.exportClause.name.text,null);
  }
  return {locals,pub,imports};
}
function closedSelection(file,selected,allowedImports) {
  const options={target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,allowJs:true,noLib:true,noResolve:true};
  const host=ts.createCompilerHost(options);host.getSourceFile=p=>p===file.fileName?file:undefined;
  const checker=ts.createProgram([file.fileName],options,host).getTypeChecker();
  const inside=d=>{let s=d;while(s.parent && s.parent!==file)s=s.parent;return selected.has(s);};
  function walk(n) {
    // Dynamic scope or a URL relative to the old projection cannot be shared
    // by merely comparing declaration text.
    need(!ts.isMetaProperty(n) && !(ts.isCallExpression(n) && n.expression.kind===ts.SyntaxKind.ImportKeyword));
    if(ts.isIdentifier(n)){
      need(n.text!=='eval');
      const p=n.parent;
      const key=ts.isPropertyAccessExpression(p)&&p.name===n ||
        ((ts.isPropertyAssignment(p)||ts.isPropertyDeclaration(p)||ts.isMethodDeclaration(p))&&p.name===n);
      if(!key){
        const sym=ts.isShorthandPropertyAssignment(p)&&p.name===n?checker.getShorthandAssignmentValueSymbol(p):checker.getSymbolAtLocation(n);
        for(const d of sym?.declarations??[]) need(inside(d)||allowedImports.has(d));
      }
    }
    ts.forEachChild(n,walk);
  }
  for(const n of selected)walk(n);
}

const printer=ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed});
const printed=(stmt,file)=>printer.printNode(ts.EmitHint.Unspecified,stmt,file).replace(/^export\s+/,'');
function originalProjection(row,raw,prior) {
  const p=row.projection, {original,emitted,file}=parseSource(row.path,raw);
  const names=p.exports, selection=p.declarations;
  need(Array.isArray(names)&&names.length&&names.every(normalName)&&new Set(names).size===names.length);
  need(Array.isArray(selection)&&selection.every(normalName)&&new Set(selection).size===selection.length);
  need(Object.keys(p.specifiers??{}).every(spec=>Object.hasOwn(p.imports??{},spec)));
  const {locals,pub,imports}=exportsAndLocals(file);
  need(names.every(n=>pub.get(n)===n && selection.includes(n)));
  const selected=new Set(selection.map(n=>need(locals.get(n))));
  const required=[],allowedImports=new Set();
  for(const [spec,uses] of Object.entries(p.imports??{})) {
    const target=relImport(p.target,p.specifiers?.[spec]??spec);
    need(target && Array.isArray(uses) && uses.length && uses.every(normalName));
    for(const n of uses){
      const b=imports.get(n);
      need(b?.spec===spec && b.name===n);allowedImports.add(b.node);
    }
    required.push({spec,target,names:uses});
  }
  closedSelection(file,selected,allowedImports);
  // Authenticate both the previous generator's public namespace and the
  // declaration initializers after the complete runtime's own TS erasure.
  need(browserDeclarations(original,p)===prior);
  const old=jsTree('projection.js',prior);
  need(!old.parseDiagnostics.length);
  const prev=exportsAndLocals(old);
  need(prev.pub.size===names.length && names.every(n=>prev.pub.get(n)===n));
  for(const n of selection)need(printed(need(prev.locals.get(n)),old)===printed(locals.get(n),file));
  return {path:row.path,target:p.target,ownerTarget:targetOf(row.path),names:[...names],required,emitted};
}

const forwarding=(path,target,names)=>'export { '+names.join(', ')+' } from '+JSON.stringify(relative(path,target))+';\n';

// A native implementation has its own process and cannot provide a JS value.
// An original web import may therefore require a second, browser-side output.
export function nativeOnlyBrowserSources(adapted){
  return new Set([...adapted.values()].filter(row=>row.track==='runtime'&&row.path.endsWith('.ts')&&
    row.targets?.length&&row.targets.every(t=>t.startsWith('runtime/'))).map(row=>row.path));
}

// A previously emitted subset and a complete, import-free module can both
// own the same public function. Keep one function identity for both paths.
export function existingProjectionForwards({sources,adapted,generated,owners}) {
  const byTarget=new Map(),result=new Map();
  for(const row of adapted.values())for(const t of new Set(row.targets??[]))byTarget.set(t,(byTarget.get(t)??0)+1);
  for(const row of adapted.values()){
    const p=row.projection,b=row.browserModule,raw=sources.get(row.path);
    if(!p||!b||!raw||owners.get(row.path)!==b.target||!appTarget(p.target)||!appTarget(b.target)||
      p.target===b.target||byTarget.get(p.target)!==1||byTarget.get(b.target)!==1||
      !generated.has(p.target)||!generated.has(b.target)||Object.keys(b.imports??{}).length)continue;
    freshBytes(row,raw);
    try{
      const {original,file}=parseSource(row.path,raw);
      if(!file.statements.length||!file.statements.every(ts.isFunctionDeclaration))continue;
      const c=originalProjection(row,raw,generated.get(p.target).toString());
      if(c.required.length||browserModule(original,b)!==generated.get(b.target).toString())continue;
      result.set(p.target,{path:row.path,target:p.target,ownerTarget:b.target,names:c.names,js:forwarding(p.target,b.target,c.names)});
    }catch(e){if(e!==skip)throw e;}
  }
  return result;
}

export function projectionFacadeCandidates({sources,adapted,generated,owners=new Map(),resolve,forwards=new Map()}) {
  const all=[...adapted.values()], byPath=new Map(), targets=new Map(), result=new Map();
  for(const row of all) {
    byPath.set(row.path,(byPath.get(row.path)??0)+1);
    for(const t of new Set([...(row.targets??[]),row.projection?.target].filter(Boolean)))
      targets.set(t,(targets.get(t)??0)+1);
  }
  const reserved=new Set(owners.values());
  for(const row of all) {
    const p=row.projection,path=row.path;
    if(!p||!sources.has(path)||!path.endsWith('.ts')||byPath.get(path)!==1||targets.get(p.target)!==1||
       !appTarget(p.target)||reserved.has(p.target)||reserved.has(targetOf(path))||
       owners.has(path)||row.browserModule||row.browserHook||row.retainBrowserValue||
       generated.has(targetOf(path))||!generated.has(p.target))continue;
    // Another executable emitted for the same original might supply competing
    // value identities. Declaration files and native outputs have no JS value.
    if(row.targets?.some(t=>t!==p.target&&t.startsWith('app/')&&/\.(?:[cm]?[jt]sx?|svelte)$/.test(t)&&!t.endsWith('.d.ts')))continue;
    const raw=sources.get(path);
    freshBytes(row,raw);
    try {
      const c=originalProjection(row,raw,generated.get(p.target).toString());
      // Publishing a complete graph while its old projection still imports a
      // different helper would create two owners. Check relative imports before
      // granting the linker permission to visit this source at all.
      for(const dep of c.required){
        const dest=need(resolve?.(dep.spec,path));
        const owner=owners.get(dest)??targetOf(dest),via=forwards.get(dep.target);
        if(owner!==dep.target)need(via?.path===dest&&via.ownerTarget===owner&&dep.names.every(n=>via.names.includes(n)));
        dep.ownerTarget=owner;
      }
      result.set(path,c);
    }catch(err){if(err!==skip)throw err;}
  }
  return result;
}

// values must be the accepted, live rows from the complete ES module linker
// in this generation. Convert the old surface only as part of the same commit
// to the output map that retains the verified backing module.
export function browserProjectionFacades({candidates,values}) {
  const rows=[...values],result=new Map(),targets=new Set(),paths=new Set();
  for(const row of rows){
    if(paths.has(row.path)||targets.has(row.target))throw Error('Duplicate full browser value owner: '+row.path);
    paths.add(row.path);targets.add(row.target);
  }
  for(const row of rows){
    if(!row.dependencies || [...row.dependencies].some(p=>!paths.has(p)))
      throw Error('Incomplete checked browser graph: '+row.path);
    const c=candidates.get(row.path);
    if(!c)continue;
    if(!row.runtime||c.target===row.target||c.ownerTarget!==row.target||
        !row.links||row.js!==linkClientSource(row.path,c.emitted,row.links))
      throw Error('Full browser implementation differs from projection source: '+row.path);
    const importsProven=c.required.every(({spec,ownerTarget})=>
      Object.hasOwn(row.links,spec)&&relImport(row.target,row.links[spec])===ownerTarget);
    if(!importsProven)throw Error('Full browser implementation differs from original projection import owner: '+row.path);
    const js=forwarding(c.target,row.target,c.names);
    result.set(row.path,{target:c.target,ownerTarget:row.target,names:c.names,js});
  }
  return result;
}
