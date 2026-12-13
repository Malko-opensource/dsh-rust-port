import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {parseModule} from './language.mjs';
import {exactTsAlias,linkedBuildResolver} from './linked-scalar-build.mjs';

const unknown=Symbol('unknown runtime binding');
const nameOk=name=>typeof name==='string'&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(name);
const primitive=type=>['string','number','boolean'].includes(type);
export function linkedOwners(sources,registries,{packages=new Map(),tracked=sources,paths={},buildInputs}={}) {
  const built=linkedBuildResolver({buildInputs,tracked,paths,sources});
  const localOwners=new Map(),known=new Map(),ready=new Set(),infos=new Map(),cache=new Map(),digests=new Map();
  const id=(p,n)=>p+'\0'+n;
  function verify(row){
    if(!sources.has(row.path))return false;
    if(!digests.has(row.path)){
      const bytes=Buffer.from(sources.get(row.path));digests.set(row.path,createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'));
    }
    if(digests.get(row.path)!==row.gitBlob||!nameOk(row.module))throw Error('stale or invalid linked scalar registry: '+row.path);
    return true;
  }
  function add(row,name,entry){
    if(!nameOk(name)||!primitive(entry.type)||entry.params?.some(p=>!primitive(p)))return;
    const k=id(row.path,name);
    if(!known.has(k))known.set(k,{...entry,path:row.path,name});
  }
  for(const r of registries.scalarModules??[])if(verify(r)){
    const functions=new Map(r.functions.map(f=>[f.name,f])),writes=info(r.path).writes;
    function stable(name,seen=new Set()){
      if(writes.has(name)||writes.has('*'))return false;
      if(seen.has(name))return true;
      const next=new Set(seen).add(name);
      return functions.get(name)?.calls.every(n=>stable(n,next))??false;
    }
    for(const fn of r.functions)if(stable(fn.name)){
      const owner={kind:'function',params:fn.params.map(p=>p.type),type:fn.type,rust:'crate::scalar_functions::'+r.module+'::f_'+fn.name};
      if(fn.exported)add(r,fn.name,owner);
      else localOwners.set(id(r.path,fn.name),{...owner,path:r.path,name:fn.name});
    }
    for(const c of r.exportedConstants)add(r,c.name,{kind:'constant',type:c.type,rust:'crate::scalar_functions::'+r.module+'::C_'+c.name});
    if(r.whole&&completeSurface(r.path))ready.add(r.path);
  }
  for(const r of registries.rust??[])if(verify(r)){
    const m=parseModule(r.path,sources.get(r.path).toString('utf8'));
    for(const fn of m.functions)if(fn.exported)add(r,fn.name,{kind:'function',params:fn.params.map(x=>x.type),type:fn.type,borrowed:fn.type==='string',rust:'crate::translated::'+r.module+'::'+fn.rust});
    for(const c of m.constants)if(c.exported)add(r,c.name,{kind:'constant',type:c.type,rust:'crate::translated::'+r.module+'::'+c.rust});
    if(completeSurface(r.path))ready.add(r.path);
  }
  for(const r of registries.partialScalars??[])if(verify(r))for(const c of r.exports){
    if(nameOk(c.rust))add(r,c.name,{kind:'constant',type:c.type,rust:'crate::scalar_declarations::'+r.module+'::'+c.rust});
  }
  for(const r of registries.branded??[])if(verify(r))for(const fn of r.functions){
    const t=fn.primitive==='String'?'string':'number';
    add(r,fn.name,{kind:'function',params:[t],type:t,brandFactory:true,rust:'crate::brands::'+r.module+'::f_'+fn.name});
  }
  // The data-module registry stores declarations, not public typed Rust consts.
  // Read only its direct primitive initializers, whose identity is unobservable.
  for(const r of registries.dataModules??[])if(verify(r)&&/^[A-Za-z0-9_./-]+$/.test(r.path)){
    const i=info(r.path);
    for(const name of r.exports){
      const b=i.locals.get(name),d=b?.decl;
      if(!b?.immutable||i.exports.get(name)?.local!==name||!nameOk(name)||!d?.initializer)continue;
      let n=d.initializer;
      while(ts.isAsExpression(n)||ts.isSatisfiesExpression(n)||ts.isParenthesizedExpression(n)||ts.isTypeAssertionExpression(n))n=n.expression;
      const type=ts.isStringLiteralLike(n)?'string':ts.isNumericLiteral(n)?'number':n.kind===ts.SyntaxKind.TrueKeyword||n.kind===ts.SyntaxKind.FalseKeyword?'boolean':null;
      if(!type)continue;
      const rust='crate::data_modules::lookup',get=rust+'("'+r.path+'").expect("generated module").1.iter().find(|(n, public, alias, _)| *n == "'+name+'" && *public && !*alias).expect("generated binding")';
      const arms=type==='string'?'D::Text(t) => t.encode_utf16().collect::<Vec<u16>>(), D::Units(t) => t.to_vec()':type==='boolean'?'D::Bool(v) => *v':'D::Number(v) => *v';
      add(r,name,{kind:'constant',type,rust,owned:type==='string',code:'{ use crate::data_values::Declaration as D; match &'+get+'.3 { '+arms+', _ => unreachable!("generated primitive") } }'});
    }
    if(completeSurface(r.path))ready.add(r.path);
  }
  const brands=new Map();
  for(const r of registries.branded??[])for(const t of r.types)brands.set('crate::brands::'+r.module+'::T_'+t.name,t.primitive==='String'?'string':'number');
  for(const r of registries.recordFunctions??[])if(verify(r))for(const fn of r.functions){
    const raw=fn.params.map(p=>p.rust),argTypes=raw.map(p=>brands.get(p.slice(1))??({'&[u16]':'string',bool:'boolean',f64:'number'})[p]);
    const type=({'Vec<u16>':'string',bool:'boolean',f64:'number'})[fn.result];
    if(type&&argTypes.every(primitive))add(r,fn.name,{kind:'function',params:argTypes,type,brandArgs:raw.map(p=>brands.has(p.slice(1))?p.slice(1):null),rust:'crate::record_functions::'+r.module+'::f_'+fn.name});
  }
  const facades=(registries.moduleFacades??[]).filter(verify);
  for(let before=-1;before!==ready.size;){
    before=ready.size;
    for(const r of facades)if(info(r.path).deps.every(p=>p&&ready.has(p)))ready.add(r.path);
  }
  function completeSurface(path){
    // Primitive generators can erase public types. Only a facade that supplies
    // such a surface separately can establish that the entire owner is ready.
    return info(path).file.statements.every(s=>{
      if(ts.isImportDeclaration(s))return !!s.importClause?.isTypeOnly&&!s.attributes;
      if(ts.isExportDeclaration(s))return !s.moduleSpecifier&&s.exportClause&&ts.isNamedExports(s.exportClause)&&!s.exportClause.elements.length;
      if(ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s))return !s.modifiers?.length;
      return ts.isFunctionDeclaration(s)||ts.isVariableStatement(s);
    });
  }
  function target(path,spec){
    if(typeof spec!=='string'||/[?#\\]/.test(spec))return;
    if(/^\.{1,2}\//.test(spec)){
      const base=posix.join(posix.dirname(path),spec);
      const dest=tracked.has(base)?base:base.endsWith('.js')?base.slice(0,-3)+'.ts':undefined;
      return dest?.endsWith('.ts')&&!dest.endsWith('.d.ts')&&sources.has(dest)?dest:undefined;
    }
    const match=/^(@[^/]+\/[^/]+|[^@./][^/]*)(?:\/(.+))?$/.exec(spec),pkg=match&&packages.get(match[1]);
    if(!pkg)return;
    const key=match[2]?'./'+match[2]:'.';
    const table=pkg.exports;
    const rootForm=typeof table==='string'||table&&typeof table==='object'&&!Array.isArray(table)&&Object.keys(table).every(n=>!n.startsWith('.'));
    let entry=key==='.'&&rootForm?table:table?.[key];
    if(!entry&&key.startsWith('./src/')&&pkg.exports?.['./src/*']==='./src/*')entry=key;
    let runtime,types;
    if(typeof entry==='string')runtime=entry;
    else if(entry&&typeof entry==='object'&&!Array.isArray(entry)){
      // Conditional implementations with distinct targets need the real Host
      // build's resolution. A declaration target alone supplies no code.
      const alternatives=Object.entries(entry).filter(([n])=>n!=='types');
      if(!alternatives.length||!alternatives.some(([k])=>k==='default'||k==='import')||!alternatives.every(([,v])=>v===alternatives[0][1]))return;
      runtime=alternatives[0][1];types=entry.types;
    }
    if(typeof runtime!=='string'||!runtime.startsWith('./')||runtime.split('/').includes('..'))return;
    if(runtime.startsWith('./src/')&&runtime.endsWith('.ts')){
      const dest=posix.join(pkg.root,runtime);return sources.has(dest)?dest:undefined;
    }
    if(!runtime.startsWith('./lib/types/')||!runtime.endsWith('.js')||types!==runtime.slice(0,-3)+'.d.ts')
      return built.resolve(pkg,spec,types,runtime,key);
    const dest=posix.join(pkg.root,'src',runtime.slice('./lib/types/'.length,-3)+'.ts');
    const alias=paths[spec];return sources.has(dest)&&exactTsAlias(alias,dest,tracked)?dest:undefined;
  }
  function info(path){
    if(infos.has(path))return infos.get(path);
    const file=ts.createSourceFile(path,sources.get(path).toString('utf8'),ts.ScriptTarget.Latest,true);
    const locals=new Map(),exports=new Map(),stars=[],starSpecs=[],deps=[],imports=[],nodes=[],moduleNames=new Set();
    const put=(m,k,v)=>{if(k!==undefined)m.set(k,m.has(k)?unknown:v);};
    function local(n,item){
      if(!n)return;
      if(ts.isIdentifier(n)){put(locals,n.text,item);moduleNames.add(n.text);}
      else if(ts.isBindingPattern(n))for(const e of n.elements)if(ts.isBindingElement(e))local(e.name,unknown);
    }
    const pub=s=>s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
    for(const s of file.statements){
      if(ts.isImportDeclaration(s)){
        const c=s.importClause,l=c?.namedBindings,spec=s.moduleSpecifier.text;
        const erased=!!c?.isTypeOnly; // inline type specifiers can retain the source module request
        const dest=!s.attributes&&!c?.phaseModifier&&target(path,spec);
        if(!erased)deps.push(dest);
        function imp(n,name,namespace=false,typeOnly=false){
          const item={node:n,local:n.text,name,dest,spec,namespace,typeOnly};
          local(n,typeOnly?unknown:item);if(!typeOnly)imports.push(item);
        }
        if(c?.name)imp(c.name,'default',false,erased);
        if(l&&ts.isNamespaceImport(l))imp(l.name,undefined,true,erased);
        if(l&&ts.isNamedImports(l))for(const e of l.elements)imp(e.name,(e.propertyName??e.name).text,false,erased||e.isTypeOnly);
      }else if(ts.isExportDeclaration(s)){
        if(s.isTypeOnly)continue;
        const l=s.exportClause;

        const dest=s.moduleSpecifier&&!s.attributes&&target(path,s.moduleSpecifier.text);
        if(s.moduleSpecifier)deps.push(dest);
        if(!l){stars.push(dest);starSpecs.push(s.moduleSpecifier?.text);}
        else if(ts.isNamedExports(l)){
          for(const e of l.elements)if(!e.isTypeOnly){
            const original=(e.propertyName??e.name).text;
            put(exports,e.name.text,s.moduleSpecifier?{dest,name:original,spec:s.moduleSpecifier.text}:{local:original});
          }
        }
        else put(exports,l.name.text,unknown);
      }else if(ts.isVariableStatement(s)){
        for(const d of s.declarationList.declarations){
          local(d.name,{decl:d,immutable:(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const});
          if(pub(s)&&ts.isIdentifier(d.name))put(exports,d.name.text,{local:d.name.text});
          if(ts.isIdentifier(d.name)&&d.initializer&&ts.isArrowFunction(d.initializer)&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const)
            nodes.push({node:d.initializer,name:d.name.text,exported:!!pub(s),immutable:true});
        }
      }else if(ts.isExportAssignment(s)){
        if(!s.isExportEquals)put(exports,'default',ts.isIdentifier(s.expression)?{local:s.expression.text}:unknown);
      }else if(ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s)){moduleNames.add(s.name.text);
      }else {
        local(s.name,{decl:s});
        if(pub(s))put(exports,s.modifiers.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword)?'default':s.name?.text,{local:s.name?.text});
        if(ts.isFunctionDeclaration(s)&&s.name&&s.body)nodes.push({node:s,name:s.name.text,exported:!!pub(s)});
      }
    }
    const writes=new Set();
    function written(n){
      if(ts.isIdentifier(n))writes.add(n.text);
      else if(ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isNonNullExpression(n))written(n.expression);
      else if(ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.EqualsToken)written(n.left);
      else if(ts.isObjectLiteralExpression(n))for(const p of n.properties){
        if(ts.isShorthandPropertyAssignment(p))written(p.name);
        if(ts.isPropertyAssignment(p))written(p.initializer);
        if(ts.isSpreadAssignment(p))written(p.expression);
      }else if(ts.isArrayLiteralExpression(n))for(const e of n.elements)written(ts.isSpreadElement(e)?e.expression:e);
    }
    function scan(n){
      if(ts.isBinaryExpression(n)&&n.operatorToken.kind>=ts.SyntaxKind.FirstAssignment&&n.operatorToken.kind<=ts.SyntaxKind.LastAssignment)written(n.left);
      if((ts.isPrefixUnaryExpression(n)||ts.isPostfixUnaryExpression(n))&&[ts.SyntaxKind.PlusPlusToken,ts.SyntaxKind.MinusMinusToken].includes(n.operator))written(n.operand);
      if(ts.isForOfStatement(n)||ts.isForInStatement(n))written(n.initializer);
      if(ts.isCallExpression(n)&&ts.isIdentifier(n.expression)&&n.expression.text==='eval')writes.add('*');
      if(ts.isWithStatement(n))writes.add('*');
      // A var under a module-level block is hoisted to the module (including
      // dead branches). Conservatively reserve same-spelled inner names too.
      if(ts.isVariableDeclarationList(n)&&!(n.flags&ts.NodeFlags.BlockScoped))for(const d of n.declarations){
        function reserve(p){if(ts.isIdentifier(p))moduleNames.add(p.text);else if(ts.isBindingPattern(p))for(const e of p.elements)if(ts.isBindingElement(e))reserve(e.name);}
        reserve(d.name);
      }
      ts.forEachChild(n,scan);
    }
    scan(file);
    const result={file,locals,exports,stars,starSpecs,deps,imports,nodes,moduleNames,writes};
    infos.set(path,result);return result;
  }
  function resolve(path,name,active=new Set()){
    if(!path||!sources.has(path))return unknown;
    const k=id(path,name);
    if(active.has(k))return unknown;
    if(cache.has(k))return cache.get(k);
    const i=info(path);
    if(i.file.parseDiagnostics.length)return unknown;
    const explicit=i.exports.get(name),prior=known.get(k);
    if(explicit===unknown||i.writes.has('*')||i.writes.has(explicit?.local))return unknown;
    if(prior&&explicit?.local===name&&i.locals.has(name)&&i.locals.get(name)!==unknown)return prior;
    const next=new Set(active).add(k);
    let result;
    if(explicit){
      if('local' in explicit){
        let binding=i.locals.get(explicit.local);
        if(binding?.immutable&&binding.decl?.initializer&&ts.isIdentifier(binding.decl.initializer)){
          if(i.writes.has(binding.decl.initializer.text))return unknown;
          binding=i.locals.get(binding.decl.initializer.text);
        }
        if(binding?.dest&&binding.name)result=resolve(binding.dest,binding.name,next);
        else if(known.has(id(path,explicit.local)))result=known.get(id(path,explicit.local));
        else result=unknown;
      }else result=resolve(explicit.dest,explicit.name,next);
    }else if(name!=='default'){
      for(const dep of i.stars){
        const r=resolve(dep,name,next);
        if(r===unknown||r&&result&&(r.path!==result.path||r.name!==result.name)){result=unknown;break;}
        if(r)result=r;
      }
    }
    if(result!==unknown)cache.set(k,result);return result;
  }
  function evidence(path,name,via){
    const specs=new Set(),seen=new Set(),owner=resolve(path,name);
    function edge(p,n,spec){
      if(built.evidence.has(spec))specs.add(spec);
      if(!p||seen.has(id(p,n)))return;
      seen.add(id(p,n));
      const i=info(p),exp=i.exports.get(n);
      if(exp?.dest){edge(exp.dest,exp.name,exp.spec);return;}
      if(exp?.local){
        let b=i.locals.get(exp.local);
        if(b?.immutable&&b.decl?.initializer&&ts.isIdentifier(b.decl.initializer))b=i.locals.get(b.decl.initializer.text);
        if(b?.dest&&b.name)edge(b.dest,b.name,b.spec);
      }else for(let k=0;k<i.stars.length;k++){
        const dest=i.stars[k],r=resolve(dest,n);
        if(r&&r!==unknown&&owner&&r.path===owner.path&&r.name===owner.name)edge(dest,n,i.starSpecs[k]);
      }
    }
    edge(path,name,via);return [...specs];
  }
  // Resolve local references only to bindings whose compiled implementation
  // already existed on entry. Do not bootstrap a function from its own body.
  for(const [key,owner] of known){
    if(info(owner.path).exports.get(owner.name)?.local===owner.name)localOwners.set(key,owner);
  }
  function localOwner(path,name){
    const i=info(path),binding=i.locals.get(name),owner=localOwners.get(id(path,name));
    if(!owner||!binding?.decl||i.writes.has('*')||i.writes.has(name))return;
    if(!binding.immutable&&!ts.isFunctionDeclaration(binding.decl))return;
    return owner;
  }
  function remember(path,name,entry){known.set(id(path,name),entry);cache.clear();}
  return {info,target,resolve,localOwner,known,ready,remember,unknown,evidence,buildEvidence:built.evidence};
}
