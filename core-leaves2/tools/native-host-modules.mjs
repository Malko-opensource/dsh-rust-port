import {createHash} from 'node:crypto';
import ts from 'typescript';
import {linkedOwners} from './linked-scalar-owners.mjs';
import {programFor} from './remote-errors.mjs';
import {augmentedOrigins} from './native-module-facades.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {base,blob,hostTypes,identifier,key,miss,propSymbol,requireShape as need,wrapper} from './native-host-types.mjs';
import {nativeHostBody} from './native-host-expressions.mjs';
import {primitiveBrandProviders} from './native-brand-providers.mjs';
import {filteredHostBinding} from './native-host-initializers.mjs';

const K=ts.SyntaxKind;
const exported=n=>n.modifiers?.some(m=>m.kind===K.ExportKeyword);
const cleanFn=n=>ts.isFunctionDeclaration(n)&&n.body&&identifier(n.name?.text)&&!n.asteriskToken&&!n.typeParameters&&
  (!n.modifiers||n.modifiers.every(m=>m.kind===K.ExportKeyword));
const hash=s=>createHash('sha256').update(s).digest('hex');
const route=(row,name)=>'crate::native_host_modules::'+wireModuleId(row.path)+'::f_'+name;
function readSignature(node,d,types){
  need(d?.type&&!d.typeParameters&&!ts.isTypePredicateNode(d.type)&&node.parameters.length===d.parameters.length);
  const args=node.parameters.map((p,i)=>{
    const q=d.parameters[i];
    need(ts.isIdentifier(p.name)&&p.name.text!=='this'&&identifier(p.name.text)&&!p.initializer&&!p.dotDotDotToken&&!p.modifiers?.length&&
      ts.isIdentifier(q.name)&&p.name.text===q.name.text&&!!p.questionToken===!!q.questionToken&&!q.dotDotDotToken);
    let type=types.resolve(q.type);if(q.questionToken&&type.kind!=='optional')type=wrapper('optional',type);
    return {name:p.name.text,type,sourceType:q.type.getText(),optional:!!q.questionToken};
  });
  need(new Set(args.map(p=>p.name)).size===args.length);
  return {args,result:types.resolve(d.type),sourceResult:d.type.getText()};
}
function canonicalScalar(owner){
  if(owner.native)return owner;
  if(owner.kind==='constant'){
    let code=owner.code??owner.rust;if(owner.type==='string')code='crate::wire::WireText('+(owner.owned?code:'('+code+').to_vec()')+')';
    return {...owner,type:base[owner.type],code};
  }
  if(owner.kind!=='function'||!owner.params?.every(p=>Object.hasOwn(base,p))||!base[owner.type])return;
  return {...owner,args:owner.params.map(t=>({type:base[t]})),result:base[owner.type],invoke:args=>{
    const rendered=args.map((a,i)=>{
      if(owner.brandFactory)return a;
      if(owner.brandArgs?.[i])return '&'+owner.brandArgs[i]+'::new('+a+')';
      return owner.params[i]==='string'?'&('+a+').0':a;
    });
    let call=owner.rust+'('+rendered.join(', ')+')';
    if(owner.brandFactory)return call+'.into_inner()';
    if(owner.type==='string')call='crate::wire::WireText('+call+(owner.borrowed?'.to_vec()':'')+')';return call;
  }};
}
function pristineUndefined(n,checker){return ts.isIdentifier(n)&&n.text==='undefined'&&checker.isUndefinedSymbol(checker.getSymbolAtLocation(n));}
function hostBridge(f,sig,body,node,checker,owner){
  if(!owner||owner.parameters.length!==sig.args.length)return;
  const args=[];
  for(const [i,p]of owner.parameters.entries()){
    const k=sig.args[i].type.kind,a='arg'+i;
    if(k==='string'&&p.rust==='&[u16]')args.push('&'+a+'.0');
    else if((k==='number'&&p.rust==='f64')||(k==='boolean'&&p.rust==='bool'))args.push(a);
    else return;
  }
  const call='crate::host_function_bodies::'+f.module+'::'+owner.rustName+'('+args.join(', ')+').expect("certified original Host body")';
  const t=sig.result;
  if(({number:'f64',boolean:'bool',string:'WireText'})[t.kind]===owner.rustResult)return ['return '+call+';'];
  if(t.kind==='brand'&&owner.rustResult==='Value'&&sig.args.length===1&&sig.args[0].type.kind===t.primitive&&body.features.includes('nominal-cast')){
    const variant=t.primitive==='string'?'Text':'Number';
    return ['let crate::public_types::Unknown::'+variant+'(value) = '+call+' else { unreachable!("certified brand primitive") };','return '+t.rust+'::new(value);'];
  }
  const st=node.body.statements;
  if(owner.rustResult==='Value'&&st.length===1&&ts.isReturnStatement(st[0])&&st[0].expression&&pristineUndefined(st[0].expression,checker))
    return ['let crate::public_types::Unknown::Undefined = '+call+' else { unreachable!("certified undefined result") };',...body.lines];
}
function publicTypeRows(file,types){
  const out=[];
  for(const s of file.statements)if((ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s))&&exported(s)){
    if(!identifier(s.name.text))return;const t=types.names.get(key(file.fileName.slice('/pinned-port/'.length),s.name.text));if(!t)return;
    out.push({name:s.name.text,rust:t.rust});
  }
  return out;
}

export function nativeHostModules(sources,registries,{eligible=sources,candidates=eligible,packages=new Map(),tracked=sources,paths={},buildInputs,
    hostDeclarations=[],projects=[],occupied=new Map()}={}){
  const decls=new Map(hostDeclarations.map(r=>[r.path,r.declaration])),projectBlobs=new Map(projects.map(r=>[r.path,r.gitBlob]));
  const records=new Map();
  for(const r of hostDeclarations)if(eligible.has(r.path)&&sources.has(r.path)&&candidates.has(r.path)){
    if(blob(sources.get(r.path))!==r.sourceBlob||projectBlobs.get(r.project)!==r.configBlob||bindingsInvalid(r.configBlob)||records.has(r.path))throw Error('Unverified original Host build '+r.path);
    records.set(r.path,r);
  }
  const roots=[...records.keys()],impl=programFor(new Map([...decls,...sources]),packages,roots),typesProgram=programFor(decls,packages,roots);
  const checker=impl.getTypeChecker(),abiChecker=typesProgram.getTypeChecker(),types=hostTypes(sources,registries,abiChecker,packages);
  const graph=linkedOwners(sources,registries,{packages,tracked,paths,buildInputs});
  const host=new Map((registries.hostFunctionModules??[]).filter(r=>types.checked(r)).map(r=>[r.path,r]));
  const prior=new Map(),states=new Map();
  for(const [p,names]of occupied)prior.set(p,new Set(names));
  for(const [registry,rows]of Object.entries(registries)){
    if(!Array.isArray(rows)||registry==='hostFunctionModules')continue;
    for(const row of rows)if(row.path){
      const set=prior.get(row.path)??new Set();
      for(const f of [...(row.functions??[]),...(row.bodies??[])])if(f.name)set.add(f.name);
      prior.set(row.path,set);
    }
  }
  const blocked=augmentedOrigins(sources,packages,path=>graph.info(path).file);
  for(const [path,raw]of sources){
    if(!raw.includes('unique')||!raw.includes('readonly')||blocked.has(path))continue;
    const file=impl.getSourceFile('/pinned-port/'+path);if(!file)continue;
    const providers=primitiveBrandProviders(file);if(!providers)continue;
    for(const f of providers)graph.remember(path,f.name,{...f,path,native:true,kind:'function',brandIdentity:true});
    graph.ready.add(path);
  }
  for(const [path,row]of records){
    const file=impl.getSourceFile('/pinned-port/'+path),decl=typesProgram.getSourceFile('/pinned-port/'+path);
    if(!file||!decl||file.parseDiagnostics.length||decl.parseDiagnostics.length||!ts.isExternalModule(file))continue;
    const possible=file.statements.filter(st=>cleanFn(st)&&st.body.statements.some(s=>!ts.isReturnStatement(s)||s.expression));if(!possible.some(exported))continue;
    const signatures=new Map();for(const d of decl.statements)if(ts.isFunctionDeclaration(d)&&d.name&&exported(d))
      signatures.set(d.name.text,signatures.has(d.name.text)?null:d);
    const info=graph.info(path),pubTypes=publicTypeRows(file,types);
    const calls=new Map(),imports=new Map();
    for(const s of file.statements)if(ts.isImportDeclaration(s)&&!s.attributes&&!s.importClause?.isTypeOnly){
      const names=s.importClause?.namedBindings;if(!names||!ts.isNamedImports(names))continue;
      const spec=s.moduleSpecifier.text,dest=graph.target(path,spec);
      if(!dest)continue;
      for(const e of names.elements)if(!e.isTypeOnly)imports.set(checker.getSymbolAtLocation(e.name),{spec,dest,name:(e.propertyName??e.name).text});
    }
    for(const n of possible)if(!info.writes.has(n.name.text)&&!info.writes.has('*')&&signatures.has(n.name.text))
      calls.set(n.name.text,{node:n,sig:signatures.get(n.name.text),symbol:checker.getSymbolAtLocation(n.name)});
    states.set(path,{path,row,file,decl,info,imports,pubTypes,calls,functions:new Map(),initializers:new Map(),host:host.get(path),whole:false});
  }
  function aliasInputs(symbol){
    const inputs=new Set(),seen=new Set();
    while(symbol?.flags&ts.SymbolFlags.Alias&&!seen.has(symbol)){
      seen.add(symbol);
      for(const d of symbol.declarations??[]){
        const src=d.getSourceFile().fileName;if(src.startsWith('/pinned-port/'))inputs.add(src.slice('/pinned-port/'.length));
        let edge=d;while(edge&&!ts.isExportDeclaration(edge)&&!ts.isImportDeclaration(edge))edge=edge.parent;
        const spec=edge?.moduleSpecifier?.text;if(!spec||spec.startsWith('.'))continue;
        const pkg=packages.get(spec.startsWith('@')?spec.split('/').slice(0,2).join('/'):spec.split('/')[0]);if(pkg)inputs.add(pkg.root+'/package.json');
      }
      symbol=checker.getImmediateAliasedSymbol(symbol);
    }
    return [...inputs].sort();
  }
  function symbolOwner(state,n){
    const symbol=checker.getSymbolAtLocation(n),imported=state.imports.get(symbol);let owner;
    if(imported){
      owner=graph.resolve(imported.dest,imported.name);
      if(!owner||owner===graph.unknown)return;
      const typeSymbol=propSymbol(checker,n),origin=typeSymbol?.declarations?.[0];
      if(!origin||origin.getSourceFile().fileName!=='/pinned-port/'+owner.path||typeSymbol.name!==owner.name)return;
      const v=canonicalScalar(owner);return v&&{...v,...(v.brandIdentity&&{alias:n.text,trail:aliasInputs(symbol)}),specifier:imported.spec,dependency:imported.dest,
        buildSpecifiers:graph.evidence(imported.dest,imported.name,imported.spec)};
    }
    const init=state.initializers.get(n.text);
    if(init&&checker.getSymbolAtLocation(init.decl.name)===symbol)return {native:true,kind:'constant',path:state.path,name:n.text,
      rust:init.rustName,type:init.type,code:'realm.'+init.rustName+'.clone()',stateful:true};
    if(state.calls.get(n.text)?.symbol===symbol)owner=state.functions.get(n.text)?.owner;
    if(!owner&&symbol?.declarations?.some(d=>d.getSourceFile()===state.file&&ts.isVariableDeclaration(d)&&ts.isSourceFile(d.parent?.parent?.parent)))
      owner=graph.resolve(state.path,n.text);
    return owner&&owner!==graph.unknown?canonicalScalar(owner):undefined;
  }
  let changed=true;
  while(changed){
    changed=false;
    for(const state of states.values())for(const st of state.file.statements){
      if(!ts.isVariableStatement(st)||st.modifiers?.length||(st.declarationList.flags&ts.NodeFlags.BlockScoped)!==ts.NodeFlags.Const)continue;
      for(const d of st.declarationList.declarations){
        if(!ts.isIdentifier(d.name)||state.initializers.has(d.name.text)||state.info.writes.has(d.name.text)||state.info.writes.has('*'))continue;
        try{const init=filteredHostBinding(d,checker,n=>types.resolve(n,checker),n=>symbolOwner(state,n));
          state.initializers.set(init.name,{...init,decl:d});changed=true;}catch(error){if(error!==miss)throw error;}
      }
    }
    for(const state of states.values())for(const [name,{node,sig}]of state.calls){
      if(!sig||state.functions.has(name))continue;
      try{
        const signature=readSignature(node,sig,types);
        const lookup=n=>{const o=symbolOwner(state,n);return o?.stateful&&o.kind==='function'?undefined:o;};
        const body=nativeHostBody(node,signature,{checker,types,callOwner:n=>{const o=lookup(n);return o?.kind==='function'?o:undefined;},
          valueOwner:n=>{const o=lookup(n);return o?.kind==='constant'?o:undefined;}});
        const old=state.host?.functions.find(x=>x.name===name);let lines=body.lines,kind='body',canonical;
        if(old){
          lines=need(hostBridge(state.host,signature,body,node,checker,old));kind='host-abi';canonical='crate::host_function_bodies::'+state.host.module+'::'+old.rustName;
        }else if(prior.get(state.path)?.has(name)||graph.known.has(key(state.path,name))){
          const oldResolved=graph.resolve(state.path,name),old=oldResolved!==graph.unknown&&oldResolved&&canonicalScalar(oldResolved);
          need(old?.kind==='function'&&old.args.length===signature.args.length&&old.args.every((a,i)=>a.type.rust===signature.args[i].type.rust)&&old.result.rust===signature.result.rust);
          kind='scalar-abi';canonical=old.rust;lines=['return '+old.invoke(signature.args.map((_,i)=>'arg'+i))+';'];
        }
        const stateful=body.uses.some(o=>o.stateful);const rust=route(state.row,name),owner={native:true,stateful,kind:'function',path:state.path,name,rust,...signature,invoke:args=>rust+'('+args.join(', ')+')'};
        const dependencies=body.uses.map(o=>({path:o.path,name:o.name,rust:o.rust,...(o.brandIdentity&&{primitiveIdentity:o.primitive,range:o.range,alias:o.alias,trail:o.trail,sourceBlob:blob(sources.get(o.path))}),...(o.specifier&&{specifier:o.specifier,target:o.dependency,buildSpecifiers:o.buildSpecifiers})}));
        state.functions.set(name,{kind,canonical,owner,stateful,signature,dependencies,operations:body.features,
          range:[node.getStart(),node.end],line:state.file.getLineAndCharacterOfPosition(node.getStart()).line+1,lines});
        if(!stateful&&!graph.known.has(key(state.path,name)))graph.remember(state.path,name,owner);
        changed=true;
      }catch(error){if(error!==miss)throw error;}
    }
  }
  function complete(s){
    if(blocked.has(s.path)||!s.pubTypes||!s.functions.size||s.info.writes.has('*'))return false;
    for(const st of s.file.statements){
      if(cleanFn(st)&&s.functions.has(st.name.text)&&!s.functions.get(st.name.text).operations.some(op=>['field','array-length'].includes(op)))continue;
      if(ts.isVariableStatement(st)&&!st.modifiers?.length&&st.declarationList.declarations.every(d=>s.initializers.get(d.name.text)?.decl===d))continue;
      if(ts.isTypeAliasDeclaration(st)||ts.isInterfaceDeclaration(st)||ts.isEmptyStatement(st))continue;
      if(ts.isImportDeclaration(st)&&!st.attributes&&(!st.importClause?.phaseModifier||st.importClause.isTypeOnly)){
        if(st.importClause?.isTypeOnly)continue;
        const spec=st.moduleSpecifier.text,dest=graph.target(s.path,spec);
        if(!dest||!(graph.ready.has(dest)||states.get(dest)?.whole))return false;
        const c=st.importClause,b=c?.namedBindings;if(!c||c.name||!b||!ts.isNamedImports(b))return false;
        if(b.elements.some(e=>!e.isTypeOnly&&!symbolOwner(s,e.name)))return false;
        continue;
      }
      return false;
    }
    return true;
  }
  for(let progress=true;progress;){
    progress=false;for(const s of states.values())if(!s.whole&&complete(s)){s.whole=true;progress=true;}
  }
  const required=new Set();
  for(const s of states.values())for(const f of s.functions.values())for(const d of f.dependencies)
    if(d.rust.startsWith('crate::native_host_modules::'))required.add(key(d.path,d.name));
  for(const s of states.values())for(const i of s.initializers.values())if([...s.functions.values()].some(f=>f.dependencies.some(d=>d.path===s.path&&d.name===i.name)))
    for(const e of i.entries)required.add(key(e.origin,e.name));
  const modules=new Map(),files=new Map(),usedBuild=new Set(),coverage={candidates:records.size,modules:0,whole:0,bodies:0,hostFacades:0,scalarFacades:0,linkedCalls:0};
  for(const s of [...states.values()].sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0)){
    if(!s.functions.size)continue;
    if(!s.whole&&![...s.functions.values()].some(f=>f.kind==='body'||required.has(key(s.path,f.owner.name))))continue;
    const functions=[],lines=['#![allow(non_snake_case,non_camel_case_types,unused_parens,unused_variables,clippy::needless_return)]'];
    const typeExports=s.whole?s.pubTypes:[],references=new Set([s.path]),runtimeImports=[];
    const initializers=[];
    for(const i of s.initializers.values()){
      if(!s.whole&&![...s.functions.values()].some(f=>f.dependencies.some(d=>d.path===s.path&&d.name===i.name)))continue;
      initializers.push({name:i.name,range:i.range,rustName:i.rustName,type:i.type.rust,entries:i.entries});
      for(const o of i.uses){references.add(o.path);if(o.dependency)references.add(o.dependency);for(const k of o.buildSpecifiers??[])usedBuild.add(k);}
      if(i.type.inner.origin)references.add(i.type.inner.origin);
    }
    if(initializers.length){lines.push('pub struct Module {',...initializers.map(i=>'    '+i.rustName+': '+i.type+','),'}',
      'impl Module { pub fn initialize() -> Self { Self {',...initializers.map(i=>'    '+i.rustName+': '+s.initializers.get(i.name).code+','),'} } }');}
    for(const t of typeExports)lines.push('pub use '+t.rust+' as T_'+t.name+';');
    for(const [name,f]of s.functions){
      const {signature:a}=f,args=a.args.map((p,i)=>'arg'+i+': '+p.type.rust);if(f.stateful)args.unshift('realm: &Module');
      lines.push('pub fn f_'+name+'('+args.join(', ')+') -> '+a.result.rust+' {',...f.lines.map(l=>'    '+l),'}');
      for(const t of [...a.args.map(a=>a.type),a.result]){for(let x=t;x;x=x.inner){if(x.origin)references.add(x.origin);for(const p of x.inputs??[])references.add(p);}}
      for(const d of f.dependencies){
        if(d.specifier&&!d.specifier.startsWith('.')){const name=d.specifier.startsWith('@')?d.specifier.split('/').slice(0,2).join('/'):d.specifier.split('/')[0];const pkg=packages.get(name);if(pkg)references.add(pkg.root+'/package.json');}
        for(const p of d.trail??[])references.add(p);references.add(d.path);if(d.target)references.add(d.target);for(const k of d.buildSpecifiers??[])usedBuild.add(k);}
      functions.push({name,rustName:'f_'+name,kind:f.kind,stateful:f.stateful,...(f.canonical&&{canonical:f.canonical}),range:f.range,line:f.line,
        parameters:a.args.map(p=>({name:p.name,rust:p.type.rust,sourceType:p.sourceType,optional:p.optional})),
        result:a.result.rust,...(a.result.kind==='brand'&&{resultBrand:a.result.primitive}),sourceResult:a.sourceResult,operations:f.operations,dependencies:f.dependencies});
      if(f.kind==='body')coverage.bodies++;else if(f.kind==='host-abi')coverage.hostFacades++;else coverage.scalarFacades++;
      coverage.linkedCalls+=f.dependencies.filter(d=>d.rust.includes('::f_')||d.primitiveIdentity).length;
    }
    if(s.whole)for(const e of s.imports.values()){references.add(e.dest);runtimeImports.push({specifier:e.spec,path:e.dest,name:e.name});}
    const module=wireModuleId(s.path),target='runtime/src/native_host_modules/'+module+'.rs',rust=lines.join('\n')+'\n';
    files.set(target,rust);modules.set(s.path,{module,target,rust,functions,initializers,types:typeExports,whole:s.whole,inputs:[...references].sort(),
      runtimeImports,project:s.row.project,configBlob:s.row.configBlob,declarationHash:hash(s.row.declaration),gitBlob:s.row.sourceBlob});coverage.modules++;coverage.whole+=Number(s.whole);coverage.linkedCalls+=initializers.reduce((n,i)=>n+i.entries.length,0);
  }
  files.set('runtime/src/native_host_modules/mod.rs',[...modules.values()].map(r=>'pub mod '+r.module+';').join('\n')+'\n');
  return {modules,files,coverage,buildEvidence:[...usedBuild].sort().map(n=>graph.buildEvidence.get(n))};
}
function bindingsInvalid(blob){return !/^[0-9a-f]{40}$/.test(blob);}
