import ts from 'typescript';
import {linkedOwners} from './linked-scalar-owners.mjs';
import {pinnedModule,programFor} from './remote-errors.mjs';
import {preloadChecker,untyped} from './electron-forwarding-shape.mjs';
import {augmentedOrigins} from './native-module-facades.mjs';
import {rustString} from './contracts.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {identifier,importOwners} from './native-import-owners.mjs';
import {profileBody} from './native-profile-bodies.mjs';
import {callbackHandler} from './native-callback-handlers.mjs';
import {constructorText,constructorTextRust} from './native-import-text.mjs';
import {importInitialization} from './native-import-initialization.mjs';

const S=ts.SyntaxKind, absent=Symbol('absent export'), unknown=Symbol('unproved export');
const found=v=>v!==absent&&v!==unknown;
const valueKey=(path,name)=>path+'\0'+name;
const field=(x,key)=>typeof x==='object'&&x!==null&&key in x;
const prefixed=(kind,name)=>(kind==='function'?'f_':kind==='type'?'T_':'C_')+name;

function routedBindings(owner,registered){
  const memo=new Map();
  function via(result,path,spec,target,imported){
    if(!found(result))return result;
    return {...result,edges:[{source:path,specifier:spec,target,imported},...result.edges]};
  }
  function local(path,name,active=new Set()){
    const i=owner.info(path),b=i.locals.get(name);
    if(!b||b===owner.unknown||i.writes.has('*')||i.writes.has(name))return unknown;
    if(b.dest&&b.name&&!b.typeOnly)return via(resolve(b.dest,b.name,active),path,b.spec,b.dest,b.name);
    const key=valueKey(path,name),item=registered.values.get(key);
    if(item)return {item,binding:{path,name},edges:[]};
    if(b.immutable&&b.decl?.initializer){
      const ref=untyped(b.decl.initializer),k='local:'+key;
      if(ts.isIdentifier(ref)&&!active.has(k)){
        const preceding=i.locals.get(ref.text)?.decl;
        if(preceding&&!ts.isFunctionDeclaration(preceding)&&preceding.end>b.decl.pos)return unknown;
        const result=local(path,ref.text,new Set(active).add(k));
        if(found(result))return {...result,binding:{path,name}};
      }
    }
    return unknown;
  }
  function resolve(path,name,active=new Set()){
    if(!path||!name)return unknown;
    const k=valueKey(path,name);
    if(memo.has(k))return memo.get(k);
    if(active.has(k))return unknown;
    const i=owner.info(path),exp=i.exports.get(name),next=new Set(active).add(k);
    if(i.file.parseDiagnostics.length||exp===owner.unknown)return unknown;
    let v=absent;
    if(exp) {
      if(field(exp,'local'))v=local(path,exp.local,next);
      else if(exp.dest)v=via(resolve(exp.dest,exp.name,next),path,exp.spec,exp.dest,exp.name);
      else v=unknown;
    }else if(name!=='default'){
      for(const [n,dest]of i.stars.entries()){
        const other=resolve(dest,name,next);
        if(other===unknown)return unknown;
        if(other===absent)continue;
        if(found(v)&&(v.binding.path!==other.binding.path||v.binding.name!==other.binding.name))return unknown;
        if(!found(v))v=via(other,path,i.starSpecs[n],dest,name);
        else v={...v,edges:[...v.edges,{source:path,specifier:i.starSpecs[n],target:dest,imported:name},...other.edges]};
      }
    }
    if(v!==unknown)memo.set(k,v);
    return v;
  }
  function names(path,seen=new Set()){
    if(!path||seen.has(path))return [];
    const i=owner.info(path),all=new Set(i.exports.keys());seen.add(path);
    for(const dest of i.stars)for(const n of names(dest,seen))if(n!=='default')all.add(n);
    return [...all];
  }
  return {resolve,local,names};
}

function liveUses(i,checker,bindings){
  const uses=new Map(),symbols=new Map();
  for(const b of i.imports)if(bindings.has(b.local)){
    const s=checker.getSymbolAtLocation(b.node);if(s)symbols.set(s,b.local);
  }
  function visit(node,owner){
    if(ts.isImportDeclaration(node)||ts.isExportDeclaration(node)||ts.isTypeAliasDeclaration(node)||ts.isInterfaceDeclaration(node))return;
    if(ts.isExpressionWithTypeArguments(node)){
      if(ts.isHeritageClause(node.parent)&&node.parent.token===S.ExtendsKeyword&&ts.isClassLike(node.parent.parent))visit(node.expression,owner);
      return;
    }
    if(ts.isTypeNode(node))return;
    if(ts.isVariableDeclaration(node)&&ts.isIdentifier(node.name)&&ts.isVariableStatement(node.parent?.parent)&&ts.isSourceFile(node.parent.parent.parent))owner=node.name.text;
    if((ts.isFunctionDeclaration(node)||ts.isClassDeclaration(node))&&ts.isSourceFile(node.parent))owner=node.name?.text??'default';
    if(ts.isIdentifier(node)&&bindings.has(node.text)){
      const symbol=ts.isShorthandPropertyAssignment(node.parent)?checker.getShorthandAssignmentValueSymbol(node.parent):checker.getSymbolAtLocation(node);
      const n=symbols.get(symbol);
      if(n){
        const role=ts.isCallExpression(node.parent)&&node.parent.expression===node?'call':ts.isNewExpression(node.parent)&&node.parent.expression===node?'construct':
          ts.isBinaryExpression(node.parent)&&node.parent.operatorToken.kind===S.InstanceOfKeyword&&node.parent.right===node?'instanceof':'read';
        const arr=uses.get(n)??[];arr.push({at:node.getStart(i.file),line:i.file.getLineAndCharacterOfPosition(node.getStart(i.file)).line+1,owner:owner??null,role});uses.set(n,arr);
      }
    }
    ts.forEachChild(node,ch=>visit(ch,owner));
  }
  visit(i.file,undefined);return uses;
}

function getter(item,name) {
  if(item.getter==='error-tuple')return 'pub fn '+name+'(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {\n'+
    '    realm.literal('+rustString(item.path)+', '+rustString(item.name)+', '+item.factory+')\n}';
  return 'pub fn '+name+'(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {\n'+
    '    realm.load('+rustString(item.path)+').expect("generated module")['+rustString(item.name)+'].clone()\n}';
}
function rustItem(source,name){
  if(source.getter)return getter(source,name);
  return 'pub use '+source.rust+' as '+name+';';
}
function distinct(list,key){
  const seen=new Set();return list.filter(v=>{const k=key(v);if(seen.has(k))return false;seen.add(k);return true;});
}
function projected(name,result){
  const i=result.item;
  return {name,kind:i.kind,symbol:prefixed(i.kind,name),origin:i.path,local:i.name,registry:i.registry,
    ...(i.rust&&{rust:i.rust}),...(i.narrowed&&{narrowed:i.narrowed}),...(i.call&&{call:i.call}),...(i.getter&&{getter:i.getter}),...(i.factory&&{factory:i.factory}),...(i.domain&&{domain:i.domain}),
    binding:result.binding,edges:result.edges};
}

// Retain only the declaration-side barrels necessary to reconstruct a named
// public type with an independent TS compiler on the comparison machine.
function typeInputsFor(program,checker,sources,packages){
  const exports=new Map();
  function publicSymbol(path,name){
    if(!exports.has(path)){
      const tree=program.getSourceFile('/pinned-port/'+path),symbol=tree&&checker.getSymbolAtLocation(tree);
      exports.set(path,new Map((symbol?checker.getExportsOfModule(symbol):[]).map(s=>[s.name,s])));
    }
    const s=exports.get(path).get(name);
    return s&&(s.flags&ts.SymbolFlags.Alias?checker.getAliasedSymbol(s):s);
  }
  return function inputs(path,name,desired,result,visited=new Set()){
    const key=valueKey(path,name);
    if(visited.has(key))return;visited.add(key);
    const f=program.getSourceFile('/pinned-port/'+path);
    if(!f||desired.declarations?.some(d=>d.getSourceFile()===f&&d.name?.text===name))return;
    function follow(spec,original){
      const dest=pinnedModule(sources,packages,spec,path);
      if(!dest||publicSymbol(dest,original)!==desired)return false;
      result.add(dest);
      if(!spec.startsWith('.')){const pkg=packages.get(spec.split('/').slice(0,2).join('/'));if(pkg)result.add(pkg.root+'/package.json');}
      inputs(dest,original,desired,result,visited);
      return true;
    }
    for(const s of f.statements)if(ts.isExportDeclaration(s)){
      if(!s.exportClause){if(s.moduleSpecifier)follow(s.moduleSpecifier.text,name);continue;}
      if(!ts.isNamedExports(s.exportClause))continue;
      for(const e of s.exportClause.elements)if(e.name.text===name){
        const original=(e.propertyName??e.name).text;
        if(s.moduleSpecifier){follow(s.moduleSpecifier.text,original);continue;}
        for(const imp of f.statements)if(ts.isImportDeclaration(imp)){
          const c=imp.importClause,b=c?.namedBindings;
          if(c?.name?.text===original)follow(imp.moduleSpecifier.text,'default');
          if(b&&ts.isNamedImports(b))for(const a of b.elements)if(a.name.text===original)follow(imp.moduleSpecifier.text,(a.propertyName??a.name).text);
        }
      }
    }
  };
}

export function nativeImportModules(sources,registries,{eligible=sources,candidates=eligible,tracked=sources,packages=new Map(),paths={},buildInputs,generated}={}){
  const native=linkedOwners(sources,{}, {tracked,packages,paths,buildInputs}),registered=importOwners(sources,registries,generated,native.info);
  let route=routedBindings(native,registered);const start=importInitialization({...native,sources,eligible},registries);
  const modules=new Map(),pending=new Map();
  const coverage={candidates:0,knownImports:0,modules:0,whole:0,publicValues:0,reexportedValues:0,importedBindings:0,typedExports:0,importSites:0,generatedBodies:0};
  const bodyCatalog=new Map();
  const blocked=augmentedOrigins(sources,packages,p=>native.info(p).file);
  // Install actual generated source owners before routing consumers of those
  // functions through re-export barrels. Private bodies stay module-local.
  const inspected=new Set(candidates.keys());
  // A distinct adapted module can contain the same private traversal. Publish
  // that recognized body alone without upgrading its existing adapter status.
  for(const path of eligible.keys())if(!inspected.has(path)&&sources.has(path)){
    const raw=sources.get(path);if(raw.includes('flatMap')&&raw.includes('isArray')){
      const i=native.info(path),checker=preloadChecker(new Map([[path,i.file]]));
      if(i.nodes.some(f=>profileBody(f,i.file,checker,()=>undefined)?.operation==='recursive-flat-map'))inspected.add(path);
    }
  }
  for(const path of inspected){
    if(!eligible.has(path)||!sources.has(path))continue;
    const i=native.info(path);
    if(!i.nodes.length)continue;
    const ctors=new Map();
    for(const b of i.imports)if(b.dest&&identifier(b.name)&&identifier(b.local)){
      const v=route.local(path,b.local);if(found(v)&&v.item.kind==='constructor')ctors.set(b.local,v);
    }
    const localCtors=new Map();
    for(const [name,b]of i.locals){
      const v=registered.values.get(valueKey(path,name));
      if(v?.kind==='constructor'&&v.call&&b.decl?.name&&!i.writes.has(name)&&!i.writes.has('*'))localCtors.set(name,{definition:b.decl.name,item:v});
    }
    const profiled=i.file.text.includes('Reflect')||i.file.text.includes('flatMap');
    if(!ctors.size&&!localCtors.size&&!profiled)continue;
    const checker=preloadChecker(new Map([[path,i.file]])),uses=liveUses(i,checker,ctors);
    const prior=new Set(i.nodes.filter(f=>registered.values.has(valueKey(path,f.name))).map(f=>f.name));
    const bodies=importedBodies(i,checker,ctors,uses,prior);
    function typeOwner(node){
      const d=checker.getSymbolAtLocation(node)?.declarations?.[0];if(!d||!ts.isImportSpecifier(d))return;
      const imp=d.parent.parent.parent;if(!ts.isImportDeclaration(imp)||!(d.isTypeOnly||imp.importClause.isTypeOnly)||!imp.moduleSpecifier.text.startsWith('.'))return;
      const dest=pinnedModule(sources,packages,imp.moduleSpecifier.text,path),name=(d.propertyName??d.name).text,t=registered.guardTypes.get(valueKey(dest,name));
      if(!t||t.registry!=='publicTypeModules'||blocked.has(dest)||blocked.has(path))return;
      const f=native.info(dest).file,defs=f.statements.filter(x=>x.name?.text===name);
      if(defs.length!==1||!ts.isInterfaceDeclaration(defs[0])&&!ts.isTypeAliasDeclaration(defs[0])||defs[0].typeParameters||!defs[0].modifiers?.some(m=>m.kind===S.ExportKeyword))return;
      return {origin:dest,name,rust:t.rust};
    }
    for(const f of i.nodes)if(profiled&&!prior.has(f.name)&&!i.writes.has(f.name)&&!i.writes.has('*')){
      const body=profileBody(f,i.file,checker,typeOwner);if(body)bodies.push(body);
    }
    for(const entry of i.nodes)if(!prior.has(entry.name)){
      const handler=callbackHandler(entry,i.file,checker,n=>{
        const local=localCtors.get(n.text);
        if(local&&checker.getSymbolAtLocation(n)===checker.getSymbolAtLocation(local.definition))return local.item;
        if(uses.get(n.text)?.some(site=>site.at===n.getStart(i.file)))return ctors.get(n.text)?.item;
      });
      if(handler)bodies.push(handler);
    }
    if(!bodies.length)continue;
    bodyCatalog.set(path,bodies);
    for(const body of bodies)if(body.exported)registered.values.set(valueKey(path,body.name),{
      path,name:body.name,kind:'function',rust:'crate::import_modules::'+wireModuleId(path)+'::f_'+body.name,
      registry:'native-import-body',domain:body.domain,full:body.full,bodyOperation:body.operation,
      ...(body.targetType&&{narrowed:'crate::import_modules::'+wireModuleId(path)+'::narrowed_'+body.name}),
    });
  }
  route=routedBindings(native,registered);
  for(const path of inspected){
    if(!eligible.has(path)||!sources.has(path))continue;
    coverage.candidates++;
    const i=native.info(path);
    if(i.file.parseDiagnostics.length||!ts.isExternalModule(i.file))continue;
    const imports=new Map();
    for(const b of i.imports){
      if(b.namespace||!b.dest||!identifier(b.local)||!identifier(b.name))continue;
      const v=route.local(path,b.local);if(found(v))imports.set(b.local,v);
    }
    coverage.knownImports+=imports.size;
    const values=new Map();
    for(const n of route.names(path)){
      if(!identifier(n))continue;
      const v=route.resolve(path,n);if(found(v))values.set(n,v);
    }
    const reexports=[...values.values()].filter(v=>v.edges.length).length;
    const typeBoundary=values.size>0&&i.file.statements.some(s=>
      ts.isExportDeclaration(s)&&s.moduleSpecifier||ts.isImportDeclaration(s)&&s.importClause?.isTypeOnly);
    const bodies=bodyCatalog.get(path)??[];
    const freshProfile=bodies.some(b=>b.operation==='recursive-flat-map'||b.operation==='reflect-type-predicate');
    if(!freshProfile&&!reexports&&!imports.size&&!typeBoundary)continue;
    const checker=preloadChecker(new Map([[path,i.file]]));
    const uses=liveUses(i,checker,imports);
    const profileUse=[...imports].some(([n,v])=>uses.has(n)&&['recursive-flat-map','reflect-type-predicate'].includes(v.item.bodyOperation));
    const typeOnlyCandidate=!freshProfile&&!profileUse&&!reexports&&!uses.size;
    if(!freshProfile&&!profileUse&&!reexports&&(!uses.size||!values.size&&!bodies.length)&&!typeBoundary)continue;
    if(typeOnlyCandidate&&!start(path).ready)continue;
    pending.set(path,{i,values,reexports,imports,uses,bodies,typeOnlyCandidate});
  }
  // Source type symbols are checked separately from the runtime package resolver.
  // A declaration-only export can never supply a missing executable binding.
  const roots=[...pending.keys()],program=programFor(sources,packages,roots),types=program.getTypeChecker();
  const typeTrace=typeInputsFor(program,types,sources,packages);
  for(const [path,{i,values,reexports,imports,uses,bodies,typeOnlyCandidate}]of pending){
    const exportedTypes=[],unrepresented=[],typeInputs=new Set();
    for(const b of bodies)if(b.targetType){typeInputs.add(b.targetType.origin);if(blocked.has(path)||blocked.has(b.targetType.origin))unrepresented.push(b.targetType.name);}
    const file=program.getSourceFile('/pinned-port/'+path),moduleSymbol=file&&types.getSymbolAtLocation(file);
    for(const s of moduleSymbol?types.getExportsOfModule(moduleSymbol):[]){
      const name=s.name;
      const alias=!!(s.flags&ts.SymbolFlags.Alias),target=alias?types.getAliasedSymbol(s):s;
      const typeOnly=alias&&!!types.getTypeOnlyAliasDeclaration(s);
      if(!identifier(name)||!target?.declarations?.length){unrepresented.push(name);continue;}
      if(!typeOnly && target.flags&ts.SymbolFlags.Value && values.has(name)){
        const routed=values.get(name).binding, decl=target.declarations[0];
        const origin=decl.getSourceFile().fileName.replace(/^\/pinned-port\//,'');
        if(routed.path!==origin||routed.name!==target.name){values.delete(name);unrepresented.push(name);}
      }
      if(!typeOnly&&(target.flags&ts.SymbolFlags.Value)&&!values.has(name)&&!bodies.some(b=>b.exported&&b.name===name))unrepresented.push(name);
      if(target.flags&ts.SymbolFlags.Type||typeOnly){
        const def=target.declarations[0],origin=def.getSourceFile().fileName.replace(/^\/pinned-port\//,'');
        const t=registered.types.get(valueKey(origin,target.name));
        if(t&&!blocked.has(origin)&&!blocked.has(path)&&(!(target.flags&ts.SymbolFlags.Class)||typeOnly||values.get(name)?.item.kind==='constructor')){
          exportedTypes.push({name,kind:'type',origin,local:t.name,rust:t.rust,symbol:'T_'+name});
          typeTrace(path,name,target,typeInputs);
        }
        else unrepresented.push(name);
      }
    }
    if(!moduleSymbol)unrepresented.push('(module)');
    for(const s of i.file.statements){
      const names=ts.isVariableStatement(s)?s.declarationList.declarations.map(d=>d.name):
        ts.isFunctionDeclaration(s)||ts.isClassDeclaration(s)?[s.name]:[];
      for(const n of names){
        if(!n||!ts.isIdentifier(n)){unrepresented.push('(declaration)');continue;}
        const binding=route.local(path,n.text);
        if(!bodies.some(b=>b.name===n.text)&&(!found(binding)||!binding.item.full))unrepresented.push(n.text);
      }
      if(ts.isExportAssignment(s)&&!values.has('default'))unrepresented.push('default');
    }
    const init=start(path),exports=[...values].map(([n,v])=>projected(n,v));
    const imported=[...imports].filter(([n])=>uses.has(n)).map(([n,v])=>({...projected(n,v),uses:uses.get(n)}));
    const lines=['//! Source bindings mapped to their existing native definitions.','#![allow(non_snake_case, unused_imports)]'];
    for(const [n,v]of values){
      if(v.item.registry!=='native-import-body'||v.item.path!==path||v.item.name!==n)lines.push(rustItem(v.item,prefixed(v.item.kind,n)));
      if(v.item.narrowed&&(v.item.path!==path||v.item.name!==n))lines.push('pub use '+v.item.narrowed+' as narrowed_'+n+';');
      if(v.item.call)lines.push('pub use '+v.item.call+' as f_'+n+';');
    }
    for(const t of exportedTypes)lines.push('pub use '+t.rust+' as '+t.symbol+';');
    if(imported.length){
      lines.push('pub(crate) mod imports {');
      for(const b of imported){const {item}=imports.get(b.name);lines.push('    '+rustItem(item,b.symbol).replaceAll('\n','\n    '));if(item.narrowed)lines.push('    pub use '+item.narrowed+' as narrowed_'+b.name+';');if(item.call)lines.push('    pub use '+item.call+' as f_'+b.name+';');}
      lines.push('}');
    }
    for(const body of bodies)lines.push(body.rust);
    const edges=distinct([...exports,...imported].flatMap(v=>v.edges),e=>e.source+'\0'+e.specifier+'\0'+e.imported);
    const packageEntries=distinct(edges.flatMap(e=>{const p=native.buildEvidence.get(e.specifier);return p?.path===e.target?[p]:[];}),e=>e.specifier);
    const whole=init.ready&&!unrepresented.length&&[...values.values()].every(v=>v.item.full)&&bodies.every(b=>b.full);
    if(typeOnlyCandidate&&!whole)continue;
    modules.set(path,{rust:lines.join('\n')+'\n',exports,imports:imported,types:exportedTypes,bodies:bodies.map(({rust,...b})=>b),
      initialization:init,typeInputs:[...typeInputs].sort(),unrepresented:[...new Set(unrepresented)],packageEntries,whole});
    coverage.modules++;coverage.whole+=Number(whole);
    coverage.publicValues+=exports.length;coverage.reexportedValues+=exports.filter(v=>v.edges.length).length;coverage.importedBindings+=imported.length;
    coverage.typedExports+=exportedTypes.length;coverage.importSites+=imported.reduce((n,v)=>n+v.uses.length,0);coverage.generatedBodies+=bodies.length;
  }
  return {modules,coverage};
}

function importedBodies(i,checker,imports,uses,already){
  const result=[];
  for(const f of i.nodes){
    if(already.has(f.name)||!identifier(f.name))continue;
    const node=f.node;let stmt=node.body;
    if(!stmt||node.asteriskToken||node.typeParameters||node.modifiers?.some(m=>m.kind!==S.ExportKeyword))continue;
    let throwing=false;
    if(ts.isBlock(stmt)){
      if(stmt.statements.length!==1)continue;
      const s=stmt.statements[0];throwing=ts.isThrowStatement(s);
      if(!throwing&&!ts.isReturnStatement(s)||!s.expression)continue;
      stmt=s.expression;
    }
    stmt=untyped(stmt);
    const test=ts.isBinaryExpression(stmt)&&stmt.operatorToken.kind===S.InstanceOfKeyword;
    if(!test&&!ts.isNewExpression(stmt))continue;
    const callee=test?stmt.right:stmt.expression;
    if(!ts.isIdentifier(callee)||!uses.get(callee.text)?.some(site=>site.at===callee.getStart(i.file)))continue;
    const target=imports.get(callee.text)?.item;
    if(target?.kind!=='constructor'||!target.call)continue;
    const params=new Map();let safe=true;
    for(const p of node.parameters){
      if(!ts.isIdentifier(p.name)||p.dotDotDotToken||p.initializer||p.modifiers?.length||p.name.text==='this'||!identifier(p.name.text)){safe=false;break;}
      params.set(checker.getSymbolAtLocation(p.name),{p,decl:'p_'+p.name.text});
    }
    if(!safe||params.size!==node.parameters.length)continue;
    const body={name:f.name,exported:!!f.exported||[...i.exports.values()].some(e=>e?.local===f.name),callee:callee.text,line:i.file.getLineAndCharacterOfPosition(node.getStart(i.file)).line+1,
      domain:'initialized source module, canonical native Error realm and original parameter types'};
    const vis=body.exported?'pub':'pub(crate)';
    if(test){
      const x=untyped(stmt.left),p=ts.isIdentifier(x)&&params.get(checker.getSymbolAtLocation(x));
      if(throwing||params.size!==1||!p||p.p.type?.kind!==S.UnknownKeyword)continue;
      result.push({...body,full:false,operation:'instanceof',rust:vis+' fn f_'+f.name+'(value: Option<&crate::error_classes::NativeError>) -> bool {\n'+
        '    value.is_some_and(|error| error.instance_of(&imports::C_'+callee.text+'))\n}'});
      continue;
    }
    const args=stmt.arguments??[],sig=target.signature?.args;
    if(!sig||target.signature.implicit||args.length>sig.length||sig.slice(args.length).some(a=>!a.optional))continue;
    const requireParam=(n,type)=>{
      if(!ts.isIdentifier(n))return;
      const p=params.get(checker.getSymbolAtLocation(n));
      if(!p||p.ty&&p.ty!==type)return;
      if(type==='&crate::wire::WireText'&&p.p.type?.kind!==S.StringKeyword)return;
      if(type==='crate::error_classes::NativeCause'&&p.p.type?.kind!==S.UnknownKeyword)return;
      if(p.p.questionToken)return;
      p.ty=type;return p.decl;
    };
    const bound=[],textArguments=[];
    for(const [index,arg] of sig.entries()){
      const raw=args[index],n=raw&&untyped(raw);
      if(arg.kind==='string'){
        if(n&&ts.isStringLiteralLike(n)){
          const units=Array.from({length:n.text.length},(_,j)=>n.text.charCodeAt(j));
          bound.push('&crate::wire::WireText(vec!['+units.join(', ')+'])');
        }else if(n&&ts.isIdentifier(n)){
          const p=requireParam(n,'&crate::wire::WireText');
          if(!p){safe=false;break;}bound.push(p);
        }else{
          const parts=n&&constructorText(n,id=>requireParam(id,'&crate::wire::WireText')&&id.text);
          if(!parts){safe=false;break;}
          textArguments.push({index,parts});bound.push(constructorTextRust(parts));
        }
      }else if(arg.kind==='options'){
        if(!n){bound.push('None');continue;}
        const prop=ts.isObjectLiteralExpression(n)&&n.properties.length===1&&n.properties[0];
        if(!prop||!ts.isPropertyAssignment(prop)&&!ts.isShorthandPropertyAssignment(prop)||prop.name.getText(i.file)!=='cause'){safe=false;break;}
        const value=ts.isShorthandPropertyAssignment(prop)?checker.getShorthandAssignmentValueSymbol(prop):checker.getSymbolAtLocation(prop.initializer);
        const p=params.get(value);
        if(!p||p.p.type?.kind!==S.UnknownKeyword||p.p.questionToken){safe=false;break;}
        p.ty='crate::error_classes::NativeCause';bound.push('Some('+p.decl+')');
      }else {safe=false;break;}
    }
    // A silently discarded parameter would still be part of the original ABI.
    if(!safe||[...params.values()].some(p=>!p.ty))continue;
    const ret='crate::error_classes::NativeError',call='imports::f_'+callee.text+'('+bound.join(', ')+')';
    const rust=vis+' fn f_'+f.name+'('+[...params.values()].map(p=>p.decl+': '+p.ty).join(', ')+') -> '+
      (throwing?'Result<std::convert::Infallible, '+ret+'>':ret)+' {\n    '+(throwing?'Err('+call+')':call)+'\n}';
    result.push({...body,operation:throwing?'throw-constructor':'return-constructor',...(textArguments.length&&{textArguments}),full:true,rust});
  }
  return result;
}
