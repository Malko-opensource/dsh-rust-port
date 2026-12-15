import {createHash} from 'node:crypto';
import ts from 'typescript';
import {augmentedOrigins} from './native-module-facades.mjs';
import {linkedOwners} from './linked-scalar-owners.mjs';
import {pinnedModule} from './remote-errors.mjs';
import {rustString} from './contracts.mjs';
import {dataExpressions,need,pending,scalarCode} from './native-data-expressions.mjs';

const S=ts.SyntaxKind;
const simple=name=>typeof name==='string'&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(name);
const exported=s=>!!s.modifiers?.some(m=>m.kind===S.ExportKeyword);
const typeNode=s=>ts.isInterfaceDeclaration(s)||ts.isTypeAliasDeclaration(s);
const stored=v=>v.kind==='scalar'?v:{kind:'opaque',code:v.code};
const column=(file,node)=>file.getLineAndCharacterOfPosition(node.getStart(file)).line+1;
function unique(map,key,value){need(!map.has(key));map.set(key,value);}
function indices(sources,registries,tracked){
  const types=new Map(),existing=new Map(),primitive=new Map(),baseline=new Set(),checked=new Map();
  function per(table,p){if(!table.has(p))table.set(p,new Map());return table.get(p);}
  function verify(row){
    if(!sources.has(row.path))return false;
    if(!checked.has(row.path)){const b=Buffer.from(sources.get(row.path));checked.set(row.path,createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex'));}
    if(checked.get(row.path)!==row.gitBlob||tracked.get?.(row.path)?.blob&&tracked.get(row.path).blob!==row.gitBlob)throw Error('Stale native data owner: '+row.path);
    return true;
  }
  for(const [group,rust] of [['branded','brands'],['nativeContracts','contracts'],['recordsOnWire','wire_records'],['publicTypeModules','public_types']]){
    for(const row of registries[group]??[])if(verify(row))for(const t of row.types??[]){
      const name=t.name??t;if(simple(name)&&simple(row.module))per(types,row.path).set(name,{name,origin:row.path,rust:'crate::'+rust+'::'+row.module+'::T_'+name});
    }
  }
  for(const [group,field] of [['partialScalars','exports'],['scalarModules','exportedConstants'],['forwardedScalars','exports'],['initializerModules','items'],
    ['dataModules','exports'],['stringSets','exports'],['errorModules','tuples'],['publicTypeModules','values']]){
    for(const row of registries[group]??[])if(verify(row)){
      if(group==='dataModules')baseline.add(row.path);
      for(const v of row[field]??[]){const name=v.local??v.name??v;if(typeof name!=='string')continue;per(existing,row.path).set(name,true);
        if(['partialScalars','scalarModules'].includes(group)&&simple(row.module)&&simple(name)&&['number','string','boolean'].includes(v.type)){
          const symbol=v.rust??'C_'+name;need(simple(symbol));per(primitive,row.path).set(name,{rust:'crate::'+(group==='partialScalars'?'scalar_declarations':'scalar_functions')+'::'+row.module+'::'+symbol,type:v.type});
        }
      }
    }
  }
  for(const row of registries.rust??[])if(verify(row)){const f=ts.createSourceFile(row.path,sources.get(row.path).toString(),99,true);for(const s of f.statements)if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations)if(ts.isIdentifier(d.name))per(existing,row.path).set(d.name.text,true);}
  return {types,existing,primitive,baseline};
}

function moduleNames(file){
  const names=new Set();
  function name(n){if(!n)return;if(ts.isIdentifier(n))names.add(n.text);else if(ts.isBindingPattern(n))for(const e of n.elements)if(ts.isBindingElement(e))name(e.name);}
  for(const s of file.statements){
    if(ts.isImportDeclaration(s)){const c=s.importClause,b=c?.namedBindings;name(c?.name);if(b){if(ts.isNamespaceImport(b))name(b.name);else for(const e of b.elements)name(e.name);}}
    else if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations)name(d.name);
    else if(!typeNode(s))name(s.name);
  }
  // Hoisted var inside a top-level block can shadow an intrinsic as well.
  function scan(n){if(ts.isFunctionLike(n)||ts.isClassLike(n))return;if(ts.isVariableDeclarationList(n)&&!(n.flags&ts.NodeFlags.BlockScoped))for(const d of n.declarations)name(d.name);ts.forEachChild(n,scan);}
  scan(file);return names;
}

function importsAtRuntime(file){
  const js=ts.transpileModule(file.text,{fileName:file.fileName,compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,verbatimModuleSyntax:false}}).outputText;
  const out=ts.createSourceFile('module.js',js,99,true,ts.ScriptKind.JS), requests=[],locals=new Set();
  for(const s of out.statements)if(ts.isImportDeclaration(s)||ts.isExportDeclaration(s)){
    if(s.moduleSpecifier)requests.push(s.moduleSpecifier.text);
    if(ts.isImportDeclaration(s)){
      const c=s.importClause,b=c?.namedBindings;if(c?.name)locals.add(c.name.text);
      if(b){if(ts.isNamespaceImport(b))locals.add(b.name.text);else for(const e of b.elements)locals.add(e.name.text);}
    }
  }
  return {requests,locals};
}
function primitiveRust(v){
  if(typeof v.value==='boolean')return ['bool',String(v.value)];
  if(typeof v.value==='number')return ['f64',v.code.slice('D::Number('.length,-1)];
  if(typeof v.value==='string')return ['&[u16]','&['+Array.from({length:v.value.length},(_,i)=>v.value.charCodeAt(i)).join(', ')+']'];
}

export function nativeDataClosures(sources,registries,{eligible=sources,candidates=eligible,packages=new Map(),tracked=sources,paths={},buildInputs}={}){
  const resolver=linkedOwners(sources,{}, {packages,tracked,paths,buildInputs});
  const registry=indices(sources,registries,tracked);
  const cache=new Map(),active=new Set(),bad=new Set(),files=new Map(),fragments=new Map();
  const file=p=>{if(!files.has(p))files.set(p,ts.createSourceFile(p,sources.get(p).toString('utf8'),ts.ScriptTarget.Latest,true));return files.get(p);};
  const augmented=augmentedOrigins(sources,packages,file),reasons=new Map();
  function typeAt(p,name,seen=new Set()){
    if(!p||!sources.has(p)||augmented.has(p)||seen.has(p+'\0'+name))return;
    const direct=registry.types.get(p)?.get(name);
    if(direct&&file(p).statements.some(s=>typeNode(s)&&s.name.text===name&&exported(s)))return direct;
    seen=new Set(seen).add(p+'\0'+name);
    const targets=[];
    for(const s of file(p).statements)if(ts.isExportDeclaration(s)&&s.moduleSpecifier){
      const dest=pinnedModule(sources,packages,s.moduleSpecifier.text,p);
      if(s.exportClause&&ts.isNamedExports(s.exportClause)){const e=s.exportClause.elements.find(e=>e.name.text===name);if(e)return typeAt(dest,(e.propertyName??e.name).text,seen);}
      else if(!s.exportClause)targets.push(typeAt(dest,name,seen));
    }
    const valid=targets.filter(Boolean);return valid.length&&valid.every(v=>v.rust===valid[0].rust)?valid[0]:undefined;
  }
  function compile(path){
    if(cache.has(path))return cache.get(path);
    need(path&&sources.has(path)&&eligible.has(path)&&!active.has(path)&&!bad.has(path));
    active.add(path);let stage='invalid-esm';
    try{
      const f=file(path);need(!f.parseDiagnostics.length&&ts.isExternalModule(f)&&!f.isDeclarationFile);
      stage='executable-top-level-statement';
      need(f.statements.every(s=>ts.isVariableStatement(s)||ts.isImportDeclaration(s)||ts.isExportDeclaration(s)||typeNode(s)||ts.isEmptyStatement(s)||ts.isExportAssignment(s)));
      const declarations=[],values=new Map(),locals=new Map(),types=new Map(),typeImports=new Map(),dependencies=new Set(),edges=[],owners=[];
      let typesReady=!augmented.has(path);
      const runtime=importsAtRuntime(f),names=moduleNames(f),notes=[];
      function declare(name,v,pub,alias=false,imported=false){
        need(typeof name==='string'&&name.isWellFormed());
        declarations.push([name,pub,alias,v.code]);
        const binding=(alias||imported)&&v.origin?{origin:v.origin,local:v.local}:{origin:path,local:name};
        if(pub)unique(values,name,{...v,...binding});
        if(!alias)unique(locals,name,{...v,...binding,code:'D::Ref('+rustString(name)+')'});
      }
      const expr=dataExpressions(names,code=>{const name='@allocation:'+declarations.length;declarations.push([name,false,false,code]);return 'D::Ref('+rustString(name)+')';});
      stage='unproved-runtime-import';
      const deps=new Map();
      for(const spec of runtime.requests){
        if(deps.has(spec))continue;const target=resolver.target(path,spec),dep=compile(target);
        deps.set(spec,dep);if(dep.declarations.length)dependencies.add(target);
        edges.push({source:path,specifier:spec,target});
      }
      function foreign(dep,name){
        const v=need(dep?.values.get(name));return {...stored(v),origin:v.origin,local:v.local,code:'D::External('+rustString(dep.path)+', '+rustString(name)+')'};
      }
      for(const s of f.statements)if(ts.isImportDeclaration(s)){
        need(!s.attributes&&(s.importClause?.isTypeOnly||!s.importClause?.phaseModifier));const spec=s.moduleSpecifier.text,c=s.importClause,b=c?.namedBindings;
        function imported(local,name){
          if(runtime.locals.has(local))declare(local,foreign(deps.get(spec),name),false,false,true);
          else typeImports.set(local,{name,path:pinnedModule(sources,packages,spec,path)});
        }
        if(c?.name)imported(c.name.text,'default');
        if(b&&ts.isNamedImports(b))for(const e of b.elements)imported(e.name.text,(e.propertyName??e.name).text);
        if(b&&ts.isNamespaceImport(b))need(!runtime.locals.has(b.name.text));
      }
      stage='unsupported-data-declaration';
      for(const s of f.statements){
        if(typeNode(s)){if(exported(s)){const t=typeAt(path,s.name.text);if(t&&!s.modifiers?.some(m=>m.kind!==S.ExportKeyword))unique(types,s.name.text,t);else typesReady=false;}continue;}
        if(ts.isExportAssignment(s)){need(!s.isExportEquals);declare('default',expr.run(s.expression,locals),true);continue;}
        if(!ts.isVariableStatement(s))continue;
        need((s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&!s.modifiers?.some(m=>m.kind!==S.ExportKeyword));
        for(const d of s.declarationList.declarations){
          need(ts.isIdentifier(d.name)&&d.initializer);expr.ops.clear();expr.reads.clear();let v=expr.run(d.initializer,locals);
          const prior=registry.primitive.get(path)?.get(d.name.text);
          if(prior&&v.kind==='scalar'&&typeof v.value===prior.type){const variant={string:'Units',number:'Number',boolean:'Bool'}[prior.type];v={...v,code:'D::'+variant+'('+prior.rust+')'};owners.push({name:d.name.text,rust:prior.rust});}
          declare(d.name.text,v,exported(s));notes.push({name:d.name.text,line:column(f,d),operations:[...expr.ops],reads:[...expr.reads]});
        }
      }
      stage='unproved-export-surface';
      const stars=[];
      for(const s of f.statements)if(ts.isExportDeclaration(s)){
        need(!s.attributes);const spec=s.moduleSpecifier?.text,dep=spec&&deps.get(spec),target=spec&&pinnedModule(sources,packages,spec,path);
        if(!s.exportClause){if(!s.isTypeOnly&&dep)stars.push(dep);else typesReady=false;continue;}
        need(ts.isNamedExports(s.exportClause));
        for(const e of s.exportClause.elements){
          const name=e.name.text,local=(e.propertyName??e.name).text;need(simple(name));
          if(!s.isTypeOnly&&!e.isTypeOnly&&(dep?.values.has(local)||!spec&&locals.has(local))){
            const v=spec?foreign(dep,local):locals.get(local);declare(name,v,true,true);
            const t=spec?dep.types.get(local):registry.types.get(path)?.get(local);
            if(t)unique(types,name,t);
            if(dep&&!dep.typesReady)typesReady=false;
          }else {
            const ti=typeImports.get(local);const t=spec?typeAt(target,local):ti?typeAt(ti.path,ti.name):registry.types.get(path)?.get(local);
            if(t)unique(types,name,t);else typesReady=false;
            // An isolated transpiler can conservatively retain an erased export.
            // Never erase an actual unknown runtime binding based on its spelling.
            if(!s.isTypeOnly&&!e.isTypeOnly&&!t)throw pending;
          }
        }
      }
      const starValues=new Map(),starTypes=new Map();
      for(const dep of stars){
        if(!dep.typesReady)typesReady=false;
        for(const [name,v] of dep.values)if(name!=='default'&&!values.has(name)){
          const old=starValues.get(name);need(!old||old.origin===v.origin&&old.local===v.local);
          if(!old)starValues.set(name,foreign(dep,name));
        }
        for(const [name,t] of dep.types)if(name!=='default'&&!types.has(name)){const old=starTypes.get(name);need(!old||old.rust===t.rust);starTypes.set(name,t);}
      }
      for(const [name,v] of starValues)declare(name,v,true,true);for(const [name,t] of starTypes)types.set(name,t);
      need([...values.keys(),...types.keys()].every(simple));
      const model={path,values,types,typesReady,declarations,dependencies:[...dependencies],edges,owners,notes};
      cache.set(path,model);return model;
    }catch(e){if(e===pending){bad.add(path);reasons.set(path,stage);}throw e;}finally{active.delete(path);}
  }
  const modules=new Map(),roots=new Set();
  function emit(m){
    if(modules.has(m.path)||registry.baseline.has(m.path))return;
    for(const p of m.dependencies)emit(cache.get(p));
    const lines=['//! Pinned ECMAScript data module. Mutable exports belong to the caller\'s module realm.','#![allow(non_snake_case, unused_imports)]','use crate::data_values::{Declaration as D, Modules, Value};','pub static DECLARATIONS: crate::data_values::Declarations = &['];
    for(const [name,p,a,code]of m.declarations)lines.push('    ('+rustString(name)+', '+p+', '+a+', '+code+'),');
    lines.push('];');
    for(const name of m.values.keys())lines.push('pub fn C_'+name+'(realm: &mut Modules) -> Value {',
      '    realm.load('+rustString(m.path)+').expect("generated data module")['+rustString(name)+'].clone()','}');
    for(const [name,t] of m.types)lines.push('pub use '+t.rust+' as T_'+name+';');
    modules.set(m.path,{rust:lines.join('\n')+'\n',whole:m.typesReady&&!!m.values.size,exports:[...m.values].map(([name,v])=>({name,origin:v.origin,local:v.local})),
      types:[...m.types].map(([name,t])=>({name,origin:t.origin,rust:t.rust})),dependencies:m.dependencies,imports:m.edges,owners:m.owners,declarations:m.notes,
      packageEntries:m.edges.flatMap(e=>{const proof=resolver.buildEvidence.get(e.specifier);return proof?.path===e.target?[proof]:[];})});
  }
  for(const path of candidates.keys())try{
    const m=compile(path);
    if(!m.values.size||registry.baseline.has(path))continue;
    const novel=m.notes.some(v=>v.operations.length&&!registry.existing.get(path)?.has(v.name));
    const aggregate=m.notes.some(v=>v.operations.some(op=>op!=='unary'&&op!=='binary'))||m.edges.length;
    if(!novel&&!aggregate)continue;
    roots.add(path);emit(m);
  }catch(e){if(e!==pending)throw e;}
  for(const path of candidates.keys()){
    if(modules.has(path)||registry.baseline.has(path))continue;
    const f=file(path);if(f.parseDiagnostics.length||!ts.isExternalModule(f))continue;
    const local=new Map(),items=[],provenance=new Map(),names=moduleNames(f),expr=dataExpressions(names,()=>'<local>');
    function barrier(){for(const [n,v]of local)if(v.kind!=='scalar')local.delete(n);}
    for(const s of f.statements){
      if(typeNode(s)||ts.isImportDeclaration(s)||ts.isFunctionDeclaration(s)||ts.isExportDeclaration(s)||ts.isEmptyStatement(s))continue;
      if(!ts.isVariableStatement(s)||(s.declarationList.flags&ts.NodeFlags.BlockScoped)!==ts.NodeFlags.Const||s.modifiers?.some(m=>m.kind!==S.ExportKeyword)){barrier();continue;}
      for(const d of s.declarationList.declarations){
        if(!ts.isIdentifier(d.name)||!d.initializer){barrier();continue;}
        try{
          expr.reads.clear();expr.ops.clear();expr.inputs.clear();const v=expr.run(d.initializer,local),n=d.name.text;
          const inputs=new Set();for(const id of expr.inputs)for(const dep of provenance.get(id)??[])inputs.add(dep);
          inputs.add(n);provenance.set(n,inputs);unique(local,n,{...v,declarator:n});if(v.kind!=='scalar'||!simple(n)||!expr.ops.size||!expr.reads.size||registry.existing.get(path)?.has(n))continue;
          const ty=primitiveRust({...v,code:typeof v.value==='number'?scalarCode(v.value):v.code});if(!ty)continue;
          items.push({name:n,line:column(f,d),exported:!!exported(s),operations:[...expr.ops],reads:[...expr.reads],inputs:[...inputs],type:ty[0],code:ty[1]});
        }catch(e){if(e!==pending)throw e;barrier();}
      }
    }
    if(items.length)fragments.set(path,{domain:'original const declarator reached, unmodified standard intrinsics, proved preceding primitive bindings',rust:'#![allow(non_upper_case_globals, dead_code)]\n'+items.map(v=>(v.exported?'pub ':'pub(crate) ')+'const C_'+v.name+': '+v.type+' = '+v.code+';').join('\n')+'\n',items:items.map(({code,...v})=>v)});
  }
  const pendingByStage={};for(const p of candidates.keys())if(reasons.has(p)){
    const reason=reasons.get(p);pendingByStage[reason]=(pendingByStage[reason]??0)+1;
  }
  return {modules,fragments,coverage:{pendingByStage,rootModules:roots.size,whole:[...modules.values()].filter(v=>v.whole).length,fragmentModules:fragments.size,
    fragments:[...fragments.values()].reduce((n,v)=>n+v.items.length,0)}};
}
