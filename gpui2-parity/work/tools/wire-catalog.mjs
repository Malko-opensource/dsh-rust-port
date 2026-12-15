import ts from 'typescript';
import {basename} from 'node:path';
import {createHash} from 'node:crypto';
import {pinnedModule} from './remote-errors.mjs';
import {stringIndexedAccess, wireRecords} from './wire-records.mjs';

const sessionEventOwner = 'packages/core/session/src/types.ts';

export function wireModuleId(path) {
  return 'port_' + basename(path).split('.')[0].toLowerCase().replace(/[^a-z0-9_]/g,'_') + '_' + createHash('sha256').update(path).digest('hex').slice(0,12);
}

export function wireCatalog(paths, sources, packages, brands, eligible = sources, domains = new Map()) {
  const roots = new Set(paths), trees = new Map(), outputs = new Map(), types = new Map(), brandsByPath = new Map();
  for (const owner of brands) brandsByPath.set(owner.path,new Map(owner.types.map(t => [t.name,'crate::brands::' + owner.module + '::T_' + t.name])));
  function tree(path) {
    if (!trees.has(path)) trees.set(path,ts.createSourceFile(path,sources.get(path).toString('utf8'),ts.ScriptTarget.Latest,true));
    return trees.get(path);
  }
  // Follow explicitly type-only edges, including named imports in mixed
  // modules. Scanning a dependency never implies its runtime code was ported.
  for (const path of roots) {
    for (const stmt of tree(path).statements) {
      if (!ts.isImportDeclaration(stmt) && !ts.isExportDeclaration(stmt)) continue;
      if (!stmt.moduleSpecifier || !ts.isStringLiteral(stmt.moduleSpecifier)) continue;
      const clause = ts.isImportDeclaration(stmt) ? stmt.importClause : stmt;
      const bindings = ts.isImportDeclaration(stmt) ? clause?.namedBindings : stmt.exportClause;
      if (!clause?.isTypeOnly && !bindings?.elements?.some(spec => spec.isTypeOnly)) continue;
      const dependency = pinnedModule(sources, packages, stmt.moduleSpecifier.text, path);
      if (dependency && eligible.has(dependency)) roots.add(dependency);
    }
  }
  // Resolve ownership from the original declarations before looking at which
  // Rust definitions have been emitted. An unsupported or later-visited
  // declaration on another star arm must still make the name ambiguous.
  const unresolved = Symbol('unresolved');
  const origins = new Map();
  function owners(path, name, visited) {
    if (!path) return new Set([unresolved]);
    const key = path + '\0' + name;
    if (visited.has(key)) return new Set();
    const body = tree(path).statements;
    if (body.some(s => s.name?.text === name && s.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword)
        && !s.modifiers.some(m => m.kind === ts.SyntaxKind.DefaultKeyword))) {
      return new Set([key]);
    }
    const next = new Set([...visited,key]), stars = [];
    for (const stmt of body.filter(ts.isExportDeclaration)) {
      const target = stmt.moduleSpecifier && ts.isStringLiteral(stmt.moduleSpecifier) ?
        pinnedModule(sources,packages,stmt.moduleSpecifier.text,path) : undefined;
      if (stmt.exportClause) {
        if (!ts.isNamedExports(stmt.exportClause)) {
          if (stmt.exportClause.name?.text === name) return new Set([unresolved]);
          continue;
        }
        const match = stmt.exportClause.elements.find(e => e.name.text === name);
        if (match) {
          const original = (match.propertyName ?? match.name).text;
          if (stmt.moduleSpecifier) return owners(target,original,next);
          for (const imp of body.filter(ts.isImportDeclaration)) {
            const specs = imp.importClause?.namedBindings;
            if (!specs || !ts.isNamedImports(specs)) continue;
            const local = specs.elements.find(item => item.name.text === original);
            if (local) return owners(pinnedModule(sources,packages,imp.moduleSpecifier.text,path),
              (local.propertyName ?? local.name).text,next);
          }
          return new Set([unresolved]);
        }
      } else {
        stars.push(target);
      }
    }
    const all = new Set();
    for (const target of stars) {
      for (const origin of owners(target,name,next)) all.add(origin);
    }
    return all;
  }
  function lookup(path,name) {
    const key = path + '\0' + name;
    if (!origins.has(key)) {
      const candidates = owners(path,name,new Set());
      const found = candidates.size === 1 ? [...candidates][0] : undefined;
      origins.set(key,typeof found === 'string' ? found.split('\0') : []);
    }
    const [source, declaration] = origins.get(key);
    return brandsByPath.get(source)?.get(declaration) ?? types.get(source)?.get(declaration);
  }
  // A declaration from another package may add fields to an interface.
  // Its source-local member list alone cannot implement Pick/Omit or inheritance.
  const augmented=new Map(), eventKeys=new Map();
  const eventPayloads = new Map();
  function keyed(member) {
    const name = member.name && (ts.isComputedPropertyName(member.name) ? member.name.expression : member.name);
    if (name && (ts.isStringLiteral(name) || ts.isIdentifier(name) && name === member.name)) return name.text;
  }
  function claim(path, decl, member, base) {
    const event = keyed(member);
    if (!event) return;
    if (!eventKeys.has(event)) eventKeys.set(event, []);
    const payload = ts.isPropertySignature(member) && !member.questionToken
      && !decl.typeParameters && !decl.heritageClauses && member.type;
    eventKeys.get(event).push(payload && { path, event, payload, base, sourceStart: member.getStart(tree(path)) });
  }
  if (sources.has(sessionEventOwner)) {
    for (const stmt of tree(sessionEventOwner).statements) {
      if (!ts.isInterfaceDeclaration(stmt) || stmt.name.text !== 'SessionEventMap') continue;
      for (const member of stmt.members) {
        claim(sessionEventOwner, stmt, member, true);
      }
    }
  }
  for(const [path,bytes] of sources){
    if(!bytes.toString().includes('module'))continue;
    for(const stmt of tree(path).statements){
      if(!ts.isModuleDeclaration(stmt) || !ts.isStringLiteral(stmt.name) || !stmt.body || !ts.isModuleBlock(stmt.body))continue;
      const target=pinnedModule(sources,packages,stmt.name.text,path);
      if(!target)continue;
      for(const decl of stmt.body.statements.filter(ts.isInterfaceDeclaration)){
        lookup(target,decl.name.text);
        const [owner,name]=origins.get(target+'\0'+decl.name.text);
        if(!owner)continue;
        if(!augmented.has(owner))augmented.set(owner,new Set());
        augmented.get(owner).add(name);
        if (owner !== sessionEventOwner || name !== 'SessionEventMap') continue;
        for (const member of decl.members) claim(path, decl, member, false);
      }
    }
  }
  for (const claims of eventKeys.values()) {
    if (claims.length !== 1 || !claims[0] || claims[0].base) continue;
    const { path, event, payload, sourceStart } = claims[0];
    if (!eventPayloads.has(path)) eventPayloads.set(path, []);
    const rust = 'SessionEvent_' + createHash('sha256').update(event,'utf16le').digest('hex').slice(0,12);
    eventPayloads.get(path).push({ event, payload, rust, sourceStart });
  }

  function isSessionEventMap(target, name) {
    if (!target) return false;
    lookup(target, name);
    const [owner, declaration] = origins.get(target + '\0' + name);
    return owner === sessionEventOwner && declaration === 'SessionEventMap';
  }
  const indicesByOwner = new Map(), indexOwners = new Map();
  for (const path of roots) {
    const file = tree(path), imported = new Map();
    for (const stmt of file.statements) {
      if (!ts.isImportDeclaration(stmt) || !ts.isStringLiteral(stmt.moduleSpecifier)) continue;
      const imports = stmt.importClause?.namedBindings;
      if (!imports || !ts.isNamedImports(imports)) continue;
      for (const binding of imports.elements) {
        const name = (binding.propertyName ?? binding.name).text;
        imported.set(binding.name.text, { name, spec: stmt.moduleSpecifier.text });
      }
    }
    if (!imported.size) continue;
    function visit(node) {
      if (ts.isIndexedAccessTypeNode(node)) {
        const access = stringIndexedAccess(node);
        const binding = access && imported.get(access.name);
        if (binding && isSessionEventMap(pinnedModule(sources, packages, binding.spec, path),binding.name)) {
          const key = JSON.stringify(access.keys);
          const claims = eventKeys.get(access.keys[0]);
          if (!indexOwners.has(key) && claims?.length === 1 && claims[0] && roots.has(claims[0].path)) {
            const event = claims[0];
            const payload = access.keys.slice(1).reduce((node, field) => ts.factory.createIndexedAccessTypeNode(
              node, ts.factory.createLiteralTypeNode(ts.factory.createStringLiteral(field))
            ), event.payload);
            const rust = 'SessionEventField_' + createHash('sha256').update(key).digest('hex').slice(0,12);
            if (!indicesByOwner.has(event.path)) indicesByOwner.set(event.path, []);
            indicesByOwner.get(event.path).push({ key, payload, rust });
            indexOwners.set(key, event.path);
          }
          return;
        }
      }
      ts.forEachChild(node, visit);
    }
    visit(file);
  }
  function fields(parent,spec,name){
    const target=pinnedModule(sources,packages,spec,parent);
    if(!target || !lookup(target,name))return;
    const [owner,id]=origins.get(target+'\0'+name);
    if(!eligible.has(owner) || augmented.get(owner)?.has(id))return;
    const prefix='crate::wire_records::'+wireModuleId(owner)+'::';
    return outputs.get(owner)?.fields?.get(id)?.map(({member,target})=>({
      member,target:target.replace(/(?<![:\w])(?:T_|N_)\w+/g,local=>prefix+local),
    }));
  }
  // A dependency gains an exported Rust name only after its declaration was
  // translated. Cyclic aliases without a concrete supported type never advance.
  let advanced;
  do {
    advanced = false;
    for (const path of roots) {
      const mod = wireModuleId(path);
      const result = wireRecords(path,tree(path),(spec,name) => spec === null ? brandsByPath.get(path)?.get(name) :
        lookup(pinnedModule(sources,packages,spec,path),name),(spec,name) => {
          if (spec===null) return domains.get(path)?.get(name);
          const target=pinnedModule(sources,packages,spec,path);
          if (!target || !eligible.has(target)) return;
          lookup(target,name);
          const [owner,id]=origins.get(target+'\0'+name);
          if (eligible.has(owner)) return domains.get(owner)?.get(id);
        },(spec,name)=>fields(path,spec,name),name=>augmented.get(path)?.has(name),{
          events: eventPayloads.get(path),
          indices: indicesByOwner.get(path),
          importedIndex(spec, name, keys) {
            if (!isSessionEventMap(pinnedModule(sources, packages, spec, path),name)) return;
            const key = JSON.stringify(keys), owner = indexOwners.get(key);
            const alias = outputs.get(owner)?.indices?.get(key);
            if (alias) return 'crate::wire_records::' + wireModuleId(owner) + '::' + alias;
          },
        });
      if (!result) continue;
      if (result.types.length !== types.get(path)?.size || result.fields.size!==outputs.get(path)?.fields?.size ||
          result.indices.size !== outputs.get(path)?.indices?.size) advanced = true;
      outputs.set(path,result);
      types.set(path,new Map(result.types.map(n => [n,'crate::wire_records::' + mod + '::T_' + n])));
    }
  } while (advanced);
  // Type-only forwarding modules may be complete when every exported name has
  // one translated definition, even when the source owns several names.
  do {
    advanced = false;
    for (const path of roots) {
      if (outputs.has(path)) continue;
      const stmts = tree(path).statements;
      if (!stmts.length || !stmts.every(s=>ts.isExportDeclaration(s) && s.isTypeOnly && s.moduleSpecifier && ts.isStringLiteral(s.moduleSpecifier))) continue;
      const names = new Map(); let ok = true;
      for (const stmt of stmts) {
        const target = pinnedModule(sources,packages,stmt.moduleSpecifier.text,path);
        const entries = stmt.exportClause && ts.isNamedExports(stmt.exportClause) ? stmt.exportClause.elements.map(e=>[(e.propertyName ?? e.name).text,e.name.text]) :
          !stmt.exportClause && outputs.get(target)?.whole ? outputs.get(target).types.map(n=>[n,n]) : undefined;
        if (!entries) {ok=false;break;}
        for (const [original,name] of entries) {
          const dest = lookup(target,original);
          if (!dest || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(name) || (names.has(name) && names.get(name) !== dest)) {ok=false;break;}
          names.set(name,dest);
        }
      }
      if (ok && names.size) {
        outputs.set(path,{types:[...names.keys()], whole:true, code:'#![allow(non_camel_case_types)]\n'+[...names].map(([n,t])=>'pub use '+t+' as T_'+n+';').join('\n')+'\n'});
        types.set(path,names);advanced=true;
      }
    }
  } while (advanced);
  // A file with runtime code may also expose types owned by other modules.
  // Emit those bindings without inheriting the completion status of their owners.
  for (const path of roots) {
    const file = tree(path), prior = outputs.get(path);
    if (file.parseDiagnostics.length || prior?.whole) continue;
    const forwarding = new Map(), reserved = new Set(prior?.types);
    const counts = new Map();
    for (const stmt of file.statements) {
      if (stmt.name && ts.isIdentifier(stmt.name)) reserved.add(stmt.name.text);
      if (ts.isExportDeclaration(stmt) && stmt.exportClause && ts.isNamedExports(stmt.exportClause)) {
        for (const spec of stmt.exportClause.elements) counts.set(spec.name.text,(counts.get(spec.name.text) ?? 0) + 1);
      }
    }
    for (const stmt of file.statements.filter(ts.isExportDeclaration)) {
      if (!stmt.exportClause || !ts.isNamedExports(stmt.exportClause) || stmt.attributes) continue;
      for (const spec of stmt.exportClause.elements) {
        if (!stmt.isTypeOnly && !spec.isTypeOnly) continue;
        const name = spec.name.text;
        if (reserved.has(name) || counts.get(name) !== 1 || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) continue;
        const rust = lookup(path,name);
        const [owner,original] = origins.get(path+'\0'+name);
        if (!owner || owner===path || !eligible.has(owner) || augmented.get(owner)?.has(original)) continue;
        const definition = rust ?? domains.get(owner)?.get(original)?.rust;
        if (definition) forwarding.set(name,definition);
      }
    }
    if (!forwarding.size) continue;
    const surface = new Set([...(prior?.types ?? []), ...forwarding.keys()]);
    const whole = file.statements.every(stmt => {
      if (ts.isImportDeclaration(stmt)) return stmt.importClause?.isTypeOnly;
      if (ts.isExportDeclaration(stmt)) return !stmt.attributes && stmt.isTypeOnly && stmt.exportClause
        && ts.isNamedExports(stmt.exportClause) && stmt.exportClause.elements.every(e=>surface.has(e.name.text));
      return (ts.isInterfaceDeclaration(stmt) || ts.isTypeAliasDeclaration(stmt))
        && !stmt.modifiers?.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword)
        && (!stmt.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword) || surface.has(stmt.name.text));
    });
    const code = (prior?.code ?? '#![allow(non_camel_case_types)]\n')
      + [...forwarding].map(([name,dest])=>'pub use '+dest+' as T_'+name+';').join('\n')+'\n';
    outputs.set(path,{...prior, types:[...surface], forwarding:[...forwarding.keys()], whole, code});
  }
  return outputs;
}
