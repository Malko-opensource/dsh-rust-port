import ts from 'typescript';
import {includeProjectLocales} from './client-locale-scopes.mjs';
import {posix, resolve as absolute} from 'node:path';
import {browserCompilerEnvironment,browserCompilerSnapshot} from './browser-compiler-environment.mjs';
import {inferWithPublishedTypes} from './client-anchored-inference.mjs';
import {clientDeclaration} from './client-values.mjs';
import {linkClientSource,moduleSpecifier} from './client-modules.mjs';
import {presentationTypeTarget,presentationTypeImport} from './client-presentation-types.mjs';
import {browserTypeModuleResolver,linkedTypeModule} from './browser-type-module-links.mjs';
import {declarationScopeGroups} from './client-declaration-scopes.mjs';
import {qualifiedTypeNamespaces} from './client-qualified-namespaces.mjs';
import {browserModeTypes} from './browser-libraries.mjs';
import {acceptsComponentFragment,componentTypePath,componentFragmentResolver} from './component-type-fragments.mjs';

const declarationPath=path=>path.replace(/(?:\.d)?\.[cm]?[jt]sx?$/,'.d.ts');
const absolutePath=(root,path)=>absolute(root,path).replaceAll('\\','/');
// The TS declaration emitter can elide an explicit empty type import when no
// local binding survives. Its module augmentations still affect types such
// as ClientRemote['session'] in the source project.
export function sourceScopeImports(path,source,declaration) {
  if(!declaration||!source.includes('import'))return;
  const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
  const specs=new Set(tree.statements.filter(s=>ts.isImportDeclaration(s)&&!s.attributes&&
    s.importClause?.isTypeOnly&&!s.importClause.name&&s.importClause.namedBindings&&
    ts.isNamedImports(s.importClause.namedBindings)&&!s.importClause.namedBindings.elements.length&&
    ts.isStringLiteral(s.moduleSpecifier)).map(s=>s.moduleSpecifier.text));
  if(!specs.size)return;
  const emitted=ts.createSourceFile('emitted.d.ts',declaration,ts.ScriptTarget.Latest,true);
  function visit(node){
    const literal=moduleSpecifier(node);
    if(literal&&ts.isStringLiteralLike(literal))specs.delete(literal.text);
    ts.forEachChild(node,visit);
  }
  visit(emitted);
  if(specs.size)return {imports:[...specs],declaration:[...specs].map(spec=>'import type {} from '+JSON.stringify(spec)+';\n').join('')+declaration};
}
function relativeImport(owner,target) {
  const name=posix.relative(posix.dirname(owner),target.replace(/\.d\.ts$/,'.js'));
  return name.startsWith('.') ? name : './'+name;
}

// A module already emitted by the declaration compiler has one public identity.
// Forward through it so class members, unique symbols and interface merging
// keep the same owner for imports through either published path.
export function clientDeclarationBridge(text,entry,canonical) {
  const tree=ts.createSourceFile(entry,text,ts.ScriptTarget.Latest,true);
  if (tree.parseDiagnostics.length || !ts.isExternalModule(tree)) return;
  if (tree.statements.some(s=>ts.isExportAssignment(s)&&s.isExportEquals)) return;
  const hasDefault=tree.statements.some(s=>ts.isExportAssignment(s) || s.modifiers?.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword) ||
    ts.isExportDeclaration(s) && s.exportClause && (ts.isNamedExports(s.exportClause)
      ? s.exportClause.elements.some(e=>e.name.text==='default') : s.exportClause.name.text==='default'));
  const module=JSON.stringify(relativeImport(entry,canonical));
  return 'export * from '+module+';\n'+(hasDefault?'export { default } from '+module+';\n':'');
}

function invalidDeclarations(root,{host,options},nodes,entries,existingProgram,reuse) {
  const roots=[absolutePath(root,browserModeTypes),...entries.map(path=>absolutePath(root,nodes.get(path).target))];
  const program=existingProgram??ts.createProgram({rootNames:roots,options,host,oldProgram:reuse?.program});
  if (reuse) reuse.program=program;
  const bad=new Map();
  const diagnostics=ts.getPreEmitDiagnostics(program).filter(d=>d.category===ts.DiagnosticCategory.Error);
  if (!diagnostics.length) return bad;
  if (diagnostics.some(d=>!d.file)) throw Error('Invalid client declaration environment: '+diagnostics
    .filter(d=>!d.file).map(d=>ts.flattenDiagnosticMessageText(d.messageText,' ')).join('\n'));
  const reverse=new Map();
  for (const source of program.getSourceFiles()) {
    for (const literal of [...(source.imports ?? []),...(source.moduleAugmentations ?? [])]) {
      if (!ts.isStringLiteralLike(literal)) continue;
      const name=program.getResolvedModuleFromModuleSpecifier(literal,source)?.resolvedModule?.resolvedFileName;
      if (!name) continue;
      if (!reverse.has(name)) reverse.set(name,new Set());
      reverse.get(name).add(source.fileName);
    }
  }
  for (const d of diagnostics) if (!bad.has(d.file.fileName)) {
    bad.set(d.file.fileName,{reason:'type-check',diagnostic:d.code,
      declaration:posix.relative(absolutePath(root,'.'),d.file.fileName)});
  }
  for (const [target,cause] of bad) for (const owner of reverse.get(target) ?? []) {
    if (!bad.has(owner)) bad.set(owner,cause);
  }
  return bad;
}

// A completed JS module can use types from another translated subsystem.
// Emit its original public surface and connect it to those concrete type owners.
export function clientSurfaceLinks({root,sources,values,anchors,resolve,generated,libraries,originalProjects,routeTypes,fragments,matchTypeModule,preferOriginal,localeScopes,failures=new Map(),compilerSnapshot=browserCompilerSnapshot()}) {
  // A subsystem can already publish a tailored declaration beside the JS
  // entry. Preserve that file and its established imports.
  const roots=new Map(values.filter(r=>!r.whole && !generated.has(declarationPath(r.target))).map(r=>[r.path,r]));
  const pending=new Set(roots.keys()), nodes=new Map(), rejected=new Map();
  const fragmentFor=path=>!anchors.has(path)&&!roots.has(path)&&fragments?.(path);
  function target(path) {
    if (anchors.has(path)) return anchors.get(path);
    if (roots.has(path)) return declarationPath(roots.get(path).target);
    if (fragmentFor(path))return componentTypePath(path);
    return 'app/src/client-types/'+declarationPath(path);
  }
  const inferred=new Map(), attempted=new Set(), inferInputs={root,sources,resolve,anchors,generated,libraries};
  // Encountered imports can expose another layer of inferred public types.
  // Batch each new frontier and keep successful declarations in this graph.
  while (pending.size) {
    const needsInference=[];
    for (const path of pending) {
      const raw=sources.get(path);
      if (!raw || /@ts-(?:ignore|nocheck|expect-error)\b|^\s*\/\/\/\s*<reference/m.test(raw.toString())) {
        rejected.set(path,{owner:path,reason:raw?'compiler-directive':'missing-source'}); continue;
      }
      const own=roots.has(path)?declarationPath(roots.get(path).target):target(path);
      if (roots.has(path) && anchors.has(path)) {
        const canonical=anchors.get(path), existing=generated.get(canonical);
        const bridge=existing && canonical!==own && clientDeclarationBridge(existing.toString(),own,canonical);
        if (bridge) {
          nodes.set(path,{path,target:own,declaration:bridge,declarationOwner:canonical,
            typeLinks:{},dependencies:new Set(),scopeOwners:new Set(['generated:'+canonical])});
        } else rejected.set(path,{owner:path,reason:'canonical-declaration'});
        continue;
      }
      const proof=inferred.get(path),self=proof?.declaration??clientDeclaration(path,raw.toString(),{widenLiterals:true});
      const candidate=originalProjects?.get(path);
      const fragment=fragmentFor(path);
      const originalProject=fragment||candidate?.renderReturns||roots.has(path)&&preferOriginal?.has(path)||!self?candidate:undefined;
      const compiled=fragment?.declaration??originalProject?.declaration??self;
      const scope=sourceScopeImports(path,raw.toString(),compiled);
      const baseline=scope?.declaration??compiled;
      const routed=originalProjects&&baseline&&routeTypes?.(path,baseline,own);
      const decl=routed?.declaration??baseline;
      if (!decl) {
        rejected.set(path,{owner:path,reason:'declaration-emit'});
        if (!attempted.has(path)) needsInference.push(path);
        continue;
      }
      const tree=ts.createSourceFile(own,decl,ts.ScriptTarget.Latest,true);
      if (!ts.isExternalModule(tree) || tree.parseDiagnostics.length) {
        rejected.set(path,{owner:path,reason:'module-declaration-parse'}); continue;
      }
      const dependencies=new Set(),scopeOwners=new Set(),links=Object.create(null);
      const pinnedTypes=new Map();
      const namespaces=qualifiedTypeNamespaces(path,raw,tree,originalProject??candidate);
      let failure,augments=false;
      function inspect(n) {
        if (failure) return;
        const extension=ts.isModuleDeclaration(n) && n.parent===tree && ts.isStringLiteral(n.name) &&
          n.body && ts.isModuleBlock(n.body) && n.body.statements.every(s=>ts.isInterfaceDeclaration(s));
        if (ts.isModuleDeclaration(n) && !extension && !namespaces.has(n) || ts.isNamespaceExportDeclaration(n) ||
          ts.isImportEqualsDeclaration(n) || ts.isExportAssignment(n)&&n.isExportEquals) {
          failure={owner:path,reason:ts.SyntaxKind[n.kind]}; return;
        }
        const literal=extension ? n.name : moduleSpecifier(n);
        if (extension) augments=true;
        if (literal) {
          if (!ts.isStringLiteralLike(literal)) { failure={owner:path,reason:'dynamic-import'}; return; }
          const spec=literal.text, origin=resolve(spec,path);
          if (origin) {
            const limited=fragmentFor(origin);
            if(limited&&!acceptsComponentFragment(n,limited)){failure={owner:path,reason:'component-value-required',specifier:spec};return;}
            const to=target(origin);
            links[spec]=relativeImport(own,to);
            if (anchors.has(origin)) scopeOwners.add('generated:'+to);
            else dependencies.add(origin);
          } else if (spec==='react'&&!extension&&generated.has(presentationTypeTarget)&&presentationTypeImport(n)){
            links[spec]=relativeImport(own,presentationTypeTarget);
            scopeOwners.add('generated:'+presentationTypeTarget);
          } else if (extension || !libraries?.pin(spec,path) || !libraries.declared(spec,{
            module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler})) {
            const pin=!extension&&linkedTypeModule(n,candidate,own,matchTypeModule);
            if(!pin){failure={owner:path,reason:'unresolved-import',specifier:spec};return;}
            pinnedTypes.set(spec,pin);
            scopeOwners.add('type-package:'+spec+'#'+pin.graph);
          } else scopeOwners.add('external:'+path+'#'+spec);
        }
        ts.forEachChild(n,inspect);
      }
      inspect(tree);
      if (failure) { rejected.set(path,failure); continue; }
      for (const dep of dependencies) if (!nodes.has(dep)&&!rejected.has(dep)) pending.add(dep);
      const projectLocales=localeScopes?.(path,decl)??[];
      for(const item of projectLocales)scopeOwners.add('generated:'+item.target);
      nodes.set(path,{path,target:own,implementation:roots.has(path),typeLinks:links,dependencies,augments,scopeOwners,...(projectLocales.length&&{projectLocales}),anchoredProof:fragment?undefined:proof,originalProject,namedTypeRoutes:routed?.routes,sourceScopeImports:scope?.imports,componentFragment:fragment?.proof,
        ...(pinnedTypes.size&&{pinnedTypeModules:[...pinnedTypes.values()]}),
        declaration:includeProjectLocales(own,linkClientSource(path,decl,links,{augmentations:true}),projectLocales)});
    }
    pending.clear();
    for (const path of needsInference) attempted.add(path);
    for (const [path,proof] of inferWithPublishedTypes({...inferInputs,paths:needsInference})) {
      inferred.set(path,proof);
      rejected.delete(path);
      pending.add(path);
    }
  }
  let prior;
  do {
    prior=nodes.size;
    for (const [path,row] of nodes) {
      const missing=[...row.dependencies].find(dep=>!nodes.has(dep));
      if (missing) { rejected.set(path,rejected.get(missing)); nodes.delete(path); }
    }
  } while (nodes.size!==prior);
  for (const path of roots.keys()) if (rejected.has(path)) failures.set(path,rejected.get(path));
  if (!nodes.size) return [];
  // TypeScript merges augmentations for an entire Program. Group roots only
  // when their imports bring the same extensions into scope.
  let groups=new Map();
  const live=new Set(),completeRoots=new Set();
  for (const path of roots.keys()) if (nodes.has(path)) {
    const closure=new Set([path]), scope=new Set();
    for (const entry of closure) {
      const node=nodes.get(entry);
      if (node.augments) scope.add('augmentation:'+entry);
      for (const owner of node.scopeOwners) scope.add(owner);
      for (const dep of node.dependencies) closure.add(dep);
    }
    const key=JSON.stringify([...scope].sort());
    if (!groups.has(key)) groups.set(key,[]);
    groups.get(key).push({path,closure});
  }
  const env=browserCompilerEnvironment(root,generated,nodes,{},compilerSnapshot);
  let combined;
  if(groups.size>1){
    const mode=absolutePath(root,browserModeTypes);
    const entries=[...groups.values()].flat().map(row=>({...row,fileName:absolutePath(root,nodes.get(row.path).target)}));
    combined=ts.createProgram([mode,...entries.map(row=>row.fileName)],env.options,env.host);
    groups=declarationScopeGroups(combined,entries,[mode])??groups;
  }
  // These groups share the exact file overlay and options. Each new Program
  // keeps its own root set and checks augmentation scope independently.
  const reusableProgram = {};
  for (const group of groups.values()) {
    const bad=invalidDeclarations(root,env,nodes,group.map(row=>row.path),groups.size===1?combined:undefined,reusableProgram);
    for (const {path,closure} of group) {
      let cause;
      for (const dep of closure) {
        cause=bad.get(absolutePath(root,nodes.get(dep).target));
        if (cause) break;
      }
      if (cause) failures.set(path,cause);
      else {
        completeRoots.add(path);
        for (const dep of closure) live.add(dep);
      }
    }
  }
  // Independent public entries must also coexist when the renderer imports
  // them together. A conflicting interface merge can pass either entry alone.
  if (groups.size>1 && completeRoots.size>1) {
    const allSelected=[...groups.values()].every(group=>group.every(row=>completeRoots.has(row.path)));
    const bad=invalidDeclarations(root,env,nodes,[...completeRoots],allSelected?combined:undefined,reusableProgram);
    if (bad.size) {
      live.clear();
      for (const group of groups.values()) for (const {path,closure} of group) {
        if (!completeRoots.has(path)) continue;
        const invalid=[...closure].map(p=>bad.get(absolutePath(root,nodes.get(p).target))).find(Boolean);
        if (invalid) { completeRoots.delete(path); failures.set(path,invalid); }
        else for (const dep of closure) live.add(dep);
      }
    }
  }
  return [...live].map(path=>({...nodes.get(path),implementation:completeRoots.has(path)}));
}

// A source with inferred exports can only use declarations already available to
// its compiler. Make each successful set of public signatures available to the
// next set. A declaration produced for an implementation keeps its first owner.
export function publishedClientSurfaceLinks(input) {
  const generated=new Map(input.generated),anchors=new Map(input.anchors),published=[];
  let pending=input.values.filter(row=>!row.whole);
  const deferred=(input.deferredGroups??[input.deferredValues??[]]).map(group=>group.filter(row=>!row.whole)).filter(group=>group.length);
  const preferOriginal=new Set(deferred.flat().map(r=>r.path));
  const complete=new Map();
  const savedFragments=new Map(),scopeRetry=[];
  const matchTypeModule=browserTypeModuleResolver(input.root);
  const compilerSnapshot=browserCompilerSnapshot();
  let originalProjects,fragments,localeScopes;
  while(pending.length||deferred.length||scopeRetry.length){
    // Publish the existing graph first so new implementations cannot displace
    // its declaration owners or introduce incompatible module augmentations.
    if(!pending.length){
      originalProjects=input.originalProjects;
      if(deferred.length){pending=deferred.shift();fragments=undefined;}
      else{
        pending=scopeRetry.splice(0);
        localeScopes=input.projectLocaleScopes;
        fragments=componentFragmentResolver(input.root,originalProjects,{literalConstants:true});
      }
    }
    const passFailures=new Map();
    const rows=clientSurfaceLinks({...input,values:pending,anchors,generated,originalProjects,fragments,matchTypeModule,preferOriginal,localeScopes,compilerSnapshot,failures:passFailures});
    const candidates=rows.filter(row=>row.implementation);
    if (!candidates.length){
      if(!originalProjects && input.originalProjects?.size){originalProjects=input.originalProjects;continue;}
      if(originalProjects&&!fragments){fragments=componentFragmentResolver(input.root,originalProjects);continue;}
      if(originalProjects&&!localeScopes&&input.projectLocaleScopes)scopeRetry.push(...pending);
      for(const [path,cause] of passFailures)input.failures?.set(path,cause);
      pending=[];continue;
    }
    const nodes=new Map(rows.map(row=>[row.path,row]));
    const selected=new Set(candidates.map(r=>r.path));
    if(complete.size){
      const combined=new Map([...complete,...nodes]),env=browserCompilerEnvironment(input.root,generated,combined,{},compilerSnapshot);
      // These retries keep the same compiler host and overlay. TypeScript can
      // reuse dependency work while it checks each new root set independently.
      const reuse={};
      const bad=invalidDeclarations(input.root,env,combined,[...complete.keys(),...selected],undefined,reuse);
      // When declarations conflict across generations, retain the already
      // published graph. Check new independent roots with that same graph.
      if(bad.size){
        selected.clear();
        for(const row of candidates) {
          const roots=[...complete.keys(),...selected,row.path];
          if(!invalidDeclarations(input.root,env,combined,roots,undefined,reuse).size)selected.add(row.path);
          else passFailures.set(row.path,{owner:row.path,reason:'conflicting-public-declarations'});
        }
      }
    }
    const used=new Set(selected);
    for(const path of used)for(const dep of nodes.get(path).dependencies)used.add(dep);
    for(const path of used){
      const row=nodes.get(path);
      if(row.componentFragment){
        if(savedFragments.has(path)){
          if(savedFragments.get(path)!==row.declaration)throw Error('Conflicting component type fragment: '+path);
          continue;
        }
        savedFragments.set(path,row.declaration);
      }else if(!anchors.has(path))anchors.set(path,row.target);
      generated.set(row.target,row.declaration);
      if(selected.has(path))complete.set(path,row);
      published.push(row);
    }
    for(const path of selected)input.failures?.delete(path);
    for(const [path,cause] of passFailures)if(!selected.has(path))input.failures?.set(path,cause);
    if(!selected.size&&originalProjects&&!localeScopes&&input.projectLocaleScopes)scopeRetry.push(...pending);
    pending=selected.size?pending.filter(r=>!selected.has(r.path)):[];
  }
  return published;
}
