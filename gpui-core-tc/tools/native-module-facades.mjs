import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {parseModule} from './language.mjs';
import {pinnedModule} from './remote-errors.mjs';

const S = ts.SyntaxKind;
const nameOk = text => typeof text === 'string' && /^[A-Za-z_][A-Za-z0-9_]*$/.test(text);
const prefix = {type:'T_', function:'f_', constant:'C_', constructor:'C_', literal:'C_'};
const space = kind => kind === 'type' ? 'type' : 'value';
const key = (ns,name) => ns + ':' + name;
const incomplete = Symbol('unproven declaration or initialization');
function requireProof(ok) { if (!ok) throw incomplete; }
function isExport(stmt) { return stmt.modifiers?.some(m=>m.kind===S.ExportKeyword); }

// The registries refer to concrete Rust items. A source digest mismatch cannot
// turn an old item name into evidence for a changed initializer or function.
function rustItems(sources, registries) {
  const owners = new Map(), digests = new Map();
  function bucket(row) {
    if (!sources.has(row.path)) return;
    if (!digests.has(row.path)) {
      const bytes=Buffer.from(sources.get(row.path));
      digests.set(row.path,createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'));
    }
    if (digests.get(row.path)!==row.gitBlob) throw Error('stale facade registry source: '+row.path);
    if (!nameOk(row.module)) throw Error('invalid generated Rust module: '+row.path);
    if (!owners.has(row.path)) owners.set(row.path,new Map());
    return owners.get(row.path);
  }
  function bind(row,table,group,kind,name,symbol,visible=true) {
    if (!nameOk(name) || !nameOk(symbol)) return;
    const id=key(space(kind),name);
    const value={kind,origin:row.path,local:name,rust:'crate::'+group+'::'+row.module+'::'+symbol,visible};
    // Equivalent brand and wire aliases are installed in this precedence.
    if (!table.has(id) || !table.get(id).visible && visible) table.set(id,value);
  }
  for (const [registry,group] of [
    ['branded','brands'], ['nativeContracts','contracts'], ['recordsOnWire','wire_records'],
    ['scalarModules','scalar_functions'], ['partialScalars','scalar_declarations'], ['rust','translated'],
  ]) for (const row of registries[registry] ?? []) {
    const table=bucket(row);
    if (!table) continue;
    const add=(kind,n,visible=true) => bind(row,table,group,kind,n,prefix[kind]+n,visible);
    for (const v of row.types ?? []) add('type',v.name ?? v);
    if (registry==='branded') for (const v of row.functions) add('function',v.name);
    if (registry==='scalarModules') {
      for (const fn of row.functions) add('function',fn.name,fn.exported);
      for (const c of row.exportedConstants) add('constant',c.name);
      for (const n of row.constants) add('constant',n,false);
    }
    if (registry==='partialScalars') for (const v of row.exports) {
      bind(row,table,group,'constant',v.local ?? v.name,v.rust);
    }
    if (registry==='rust') {
      const parsed=parseModule(row.path,sources.get(row.path).toString('utf8'));
      for (const fn of parsed.functions) add('function',fn.name,fn.exported);
      for (const c of parsed.constants) add('constant',c.name,c.exported);
    }
  }
  return owners;
}

// For runtime dependencies a declarations-only package target cannot prove
// initialization. Follow only explicit relative implementation files present
// in the pinned tree. Type-only re-exports can also use its declaration map.
function runtimeTarget(path,spec,sources,tracked) {
  if (!/^\.{1,2}\//.test(spec) || spec.includes('\\') || /[?#]/.test(spec)) return;
  const base=posix.join(posix.dirname(path),spec);
  const paths=tracked.has(base) ? [base] : base.endsWith('.js') ? [base.slice(0,-3)+'.ts'] : [];
  return paths.find(p=>p.endsWith('.ts') && !p.endsWith('.d.ts') && sources.has(p));
}

export function augmentedOrigins(sources,packages,tree) {
  const blocked=new Set(),visited=new Set();
  function mark(path,name) {
    if (!path || visited.has(path+'\0'+name)) return;
    visited.add(path+'\0'+name); blocked.add(path);
    const imported=new Map();
    const statements=tree(path).statements;
    for (const s of statements) if (ts.isImportDeclaration(s) && s.importClause) {
      const target=pinnedModule(sources,packages,s.moduleSpecifier.text,path);
      const list=s.importClause.namedBindings;
      if (s.importClause.name) imported.set(s.importClause.name.text,[target,'default']);
      if (list && ts.isNamedImports(list)) for (const e of list.elements) imported.set(e.name.text,[target,(e.propertyName??e.name).text]);
    }
    for (const s of statements) {
      if (!ts.isExportDeclaration(s)) continue;
      const target=s.moduleSpecifier && pinnedModule(sources,packages,s.moduleSpecifier.text,path);
      if (!s.exportClause) mark(target,name);
      else if (ts.isNamedExports(s.exportClause)) for (const e of s.exportClause.elements) if (e.name.text===name) {
        const original=(e.propertyName??e.name).text;
        if (target) mark(target,original);
        else if (imported.has(original)) mark(...imported.get(original));
      }
    }
  }
  for (const [path,raw] of sources) {
    if (!raw.includes('module')) continue;
    for (const s of tree(path).statements) if (ts.isModuleDeclaration(s) && ts.isStringLiteral(s.name) && s.body && ts.isModuleBlock(s.body)) {
      const target=pinnedModule(sources,packages,s.name.text,path);
      if (!target) continue;
      blocked.add(target);
      for (const d of s.body.statements) if (d.name && ts.isIdentifier(d.name)) mark(target,d.name.text);
    }
  }
  return blocked;
}

export function nativeModuleFacades(sources,registries,{packages=new Map(),tracked=sources,eligible=sources,candidates=eligible,errorBindings,runtimeResolve}={}) {
  const owners=rustItems(sources,registries);
  for (const [path,items] of errorBindings??[]) {
    if (!owners.has(path)) owners.set(path,new Map());
    for (const item of items) owners.get(path).set(key(space(item.kind),item.local),item);
  }
  function tree(path) {
    return ts.createSourceFile(path,sources.get(path).toString('utf8'),ts.ScriptTarget.Latest,true);
  }
  const blocked=augmentedOrigins(sources,packages,tree);
  const complete=new Map(), active=new Set(),failed=new Set();
  function certify(path) {
    requireProof(path && eligible.has(path) && sources.has(path) && !blocked.has(path) && !failed.has(path) && !active.has(path));
    if (complete.has(path)) return complete.get(path);
    active.add(path);
    try {
      const result=compile(path,tree(path));
      complete.set(path,result);return result;
    } catch (error) {
      if (error===incomplete) failed.add(path);
      throw error;
    } finally { active.delete(path); }
  }
  function compile(path,file) {
    requireProof(!file.parseDiagnostics.length && ts.isExternalModule(file) && !file.isDeclarationFile);
    const registry=owners.get(path) ?? new Map(), locals=new Map(), publics=new Map();
    const declarations=[],dependencies=new Set(),evaluated=new Set(),imports=new Map(),named=[],stars=[];
    function note(node,action,name,extra={}) {
      const line=file.getLineAndCharacterOfPosition(node.getStart(file)).line+1;
      declarations.push({line,name,action,...extra});
    }
    function put(table,k,v) { requireProof(!table.has(k));table.set(k,v); }
    function bind(k,v,pub) { put(locals,k,v);if(pub)put(publics,k,v); }
    function sourceItem(n,kind,name,pub) {
      const ns=space(kind), item=registry.get(key(ns,name));
      requireProof(item?.kind===kind && (!pub || item.visible));
      bind(key(ns,name),item,pub);
      note(n,'generated',name,{kind,rust:item.rust});
    }
    function dependency(spec,typeOnly) {
      requireProof(typeof spec==='string');
      const target=typeOnly ? pinnedModule(sources,packages,spec,path) : (runtimeResolve ? runtimeResolve(path,spec) : runtimeTarget(path,spec,sources,tracked));
      const module=certify(target);dependencies.add(target);
      if(!typeOnly) {
        evaluated.add(target);
        if(errorBindings) {
          for(const edge of module.runtimeImports) imports.set(edge.source+'\0'+edge.specifier,edge);
          imports.set(path+'\0'+spec,{source:path,specifier:spec,target});
        }
      }
      return [target,module.publics];
    }
    function lookup(table,name,typeOnly) {
      const entries=[];
      const type=table.get(key('type',name)),value=table.get(key('value',name));
      // A value-only 'export type' can still promise typeof that value. Its
      // Rust type surface is not represented by simply dropping the export.
      if(typeOnly) {requireProof(type && (!value || errorBindings && value.kind==='constructor')); entries.push(type);}
      else {if(type)entries.push(type);if(value)entries.push(value);}
      requireProof(entries.length);
      return entries;
    }
    for (const s of file.statements) {
      if (ts.isImportDeclaration(s)) {
        const c=s.importClause,list=c?.namedBindings;
        const erased=c?.isTypeOnly || !c?.name && list && ts.isNamedImports(list) && list.elements.length>0 && list.elements.every(e=>e.isTypeOnly);
        if (erased) {
          note(s,'type-import-erased',s.moduleSpecifier.text);
          const typeRef=(alias,original) => put(locals,key('type',alias),{load:()=>lookup(dependency(s.moduleSpecifier.text,true)[1],original,true)});
          if(c.name) typeRef(c.name.text,'default');
          if(list && ts.isNamedImports(list))for(const e of list.elements)typeRef(e.name.text,(e.propertyName??e.name).text);
          continue;
        }
        requireProof(!s.attributes && !c?.phaseModifier);
        const [target,symbols]=dependency(s.moduleSpecifier.text,false);
        note(s,'pure-module-import',s.moduleSpecifier.text,{target});
        function add(alias,original,typeOnly) {
          for(const item of lookup(symbols,original,typeOnly)) put(locals,key(space(item.kind),alias),item);
        }
        if(c?.name)add(c.name.text,'default',false);
        if(list) {
          requireProof(ts.isNamedImports(list));
          for(const e of list.elements)add(e.name.text,(e.propertyName??e.name).text,e.isTypeOnly);
        }
      } else if (ts.isExportDeclaration(s)) {
        requireProof(!s.attributes && (!s.exportClause || ts.isNamedExports(s.exportClause)));
        const entries=s.exportClause?.elements;
        const typeOnly=s.isTypeOnly || entries?.length>0 && entries.every(e=>e.isTypeOnly);
        let symbols=locals,target;
        if(s.moduleSpecifier) [target,symbols]=dependency(s.moduleSpecifier.text,typeOnly);
        if(entries)for(const e of entries)named.push({node:e,symbols,original:(e.propertyName??e.name).text,name:e.name.text,typeOnly:s.isTypeOnly||e.isTypeOnly,target});
        else {requireProof(target);stars.push({node:s,symbols,typeOnly,target});}
        note(s,'export-list',s.moduleSpecifier?.text??null,target?{target}:{});
      } else if (ts.isInterfaceDeclaration(s)||ts.isTypeAliasDeclaration(s)) {
        requireProof(!s.modifiers?.some(m=>m.kind!==S.ExportKeyword));
        const name=s.name.text;
        if(isExport(s))sourceItem(s,'type',name,true);
        else {
          const item=registry.get(key('type',name));
          put(locals,key('type',name),item??{unmapped:true});
          note(s,item?'generated':'private-type-erased',name,item?{rust:item.rust}:{});
        }
      } else if (errorBindings && ts.isClassDeclaration(s)) {
        requireProof(s.name && !s.modifiers?.some(m=>m.kind!==S.ExportKeyword));
        const name=s.name.text,item=registry.get(key('value',name));
        requireProof(item?.kind==='constructor');
        if(item.baseOwner) {
          const ref=s.heritageClauses?.[0]?.types[0]?.expression;
          const parent=ref&&ts.isIdentifier(ref)&&locals.get(key('value',ref.text));
          requireProof(parent?.kind==='constructor' && parent.origin===item.baseOwner && parent.local===item.baseName);
        }
        sourceItem(s,'constructor',name,isExport(s));
        sourceItem(s,'type',name,isExport(s));
      } else if (ts.isFunctionDeclaration(s)) {
        requireProof(s.name && s.body && !s.modifiers?.some(m=>m.kind!==S.ExportKeyword));
        sourceItem(s,'function',s.name.text,isExport(s));
      } else if (ts.isVariableStatement(s)) {
        requireProof((s.declarationList.flags & ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const &&
          !s.modifiers?.some(m=>m.kind!==S.ExportKeyword));
        for(const d of s.declarationList.declarations) {
          requireProof(ts.isIdentifier(d.name) && d.initializer);
          const kind=ts.isArrowFunction(d.initializer)?'function':registry.get(key('value',d.name.text))?.kind==='literal'?'literal':'constant';
          sourceItem(d,kind,d.name.text,isExport(s));
        }
      } else if (ts.isExportAssignment(s) && !s.isExportEquals) {
        sourceItem(s,'constant','default',true);
      } else if (ts.isEmptyStatement(s)) note(s,'empty',null);
      else throw incomplete;
    }
    function expose(dest,name,item) {
      requireProof(nameOk(name) && item.visible && nameOk(item.local));
      put(dest,key(space(item.kind),name),item);
    }
    for(const {node,symbols,original,name,typeOnly,target} of named) {
      let entries=lookup(symbols,original,typeOnly);
      entries=entries.flatMap(e=>e.load?e.load():[e]);
      for(const e of entries) {expose(publics,name,e);note(node,'named-export',name,{kind:e.kind,rust:e.rust,...(target&&{target})});}
    }
    const starItems=new Map();
    for(const {node,symbols,typeOnly,target} of stars) {
      for(const [k,item] of symbols) {
        const name=k.slice(k.indexOf(':')+1);
        if(name==='default' || publics.has(k))continue;
        if(typeOnly && item.kind!=='type') { if(errorBindings && item.kind==='constructor')continue; throw incomplete; }
        const previous=starItems.get(k);
        requireProof(!previous || previous.origin===item.origin && previous.local===item.local && previous.kind===item.kind);
        starItems.set(k,item);note(node,'star-export',name,{kind:item.kind,rust:item.rust,target});
      }
    }
    for(const [k,item] of starItems)publics.set(k,item);
    const initializers = new Map();
    for(const dest of evaluated) for(const item of complete.get(dest).initializers)
      initializers.set(item.origin+'\0'+item.local,item);
    for(const item of locals.values()) if(item.origin===path && item.kind==='literal')
      initializers.set(item.origin+'\0'+item.local,item);
    return {publics,declarations,dependencies:[...dependencies].sort(),initializers:[...initializers.values()],runtimeImports:[...imports.values()]};
  }
  const result=new Map();
  for(const path of candidates.keys()) {
    try {
      const {publics,declarations,dependencies,initializers,runtimeImports}=certify(path);
      if(!publics.size)continue;
      const exports=[...publics].map(([k,item])=>{
        const name=k.slice(k.indexOf(':')+1);
        requireProof(nameOk(name) && item.visible);
        return {name,kind:item.kind,symbol:prefix[item.kind]+name,rust:item.rust,origin:item.origin,local:item.local};
      });
      const code='// Public bindings of the pinned, initialization-checked TypeScript module.\n'+exports.map(e=>'pub use '+e.rust+' as '+e.symbol+';').join('\n')+'\n';
      result.set(path,{exports,declarations,dependencies,code,...(errorBindings && {initializers,runtimeImports})});
    }catch(error){if(error!==incomplete)throw error;}
  }
  return result;
}
