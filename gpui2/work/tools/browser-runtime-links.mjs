import ts from 'typescript';
import {posix, resolve as absolute} from 'node:path';
import {rolldown} from 'rolldown';
import {isDeepStrictEqual} from 'node:util';
import {browserRuntimeIdentifierAllowed,clientValueSource,stableBrowserSyntax} from './client-values.mjs';
import {browserCompilerEnvironment} from './browser-compiler-environment.mjs';
import {linkClientSource,moduleSpecifier} from './client-modules.mjs';
import {browserModeRead,browserModeTypes} from './browser-libraries.mjs';
import {inferWithPublishedTypes} from './client-anchored-inference.mjs';
import {inferClientDeclarations} from './client-inference.mjs';
import {projectionRequestNames} from './browser-projection-owners.mjs';

const full=(root,path)=>absolute(root,path).replaceAll('\\','/');
const targetOf=path=>'app/src/client-modules/'+path.replace(/\.ts$/,'.js');
function ref(from,to) {
  const spec=posix.relative(posix.dirname(from),to);
  return spec.startsWith('.')?spec:'./'+spec;
}
function functionSourceRead(n) {
  const prototype=n.parent,method=prototype?.parent,call=method?.parent;
  return ts.isIdentifier(n)&&n.text==='Function'&&ts.isPropertyAccessExpression(prototype)&&
    prototype.expression===n&&prototype.name.text==='prototype'&&ts.isPropertyAccessExpression(method)&&
    method.expression===prototype&&method.name.text==='toString'&&ts.isPropertyAccessExpression(call)&&
    call.expression===method&&call.name.text==='call'&&ts.isCallExpression(call.parent)&&call.parent.expression===call;
}
function prune(nodes,failures) {
  let changed;
  do {
    changed=false;
    for (const [path,row] of nodes) {
      const lost=[...row.dependencies].find(dep=>!nodes.has(dep));
      if (!lost) continue;
      failures.set(path,{reason:'missing-dependency',dependency:lost});
      nodes.delete(path);
      changed=true;
    }
  } while (changed);
}

// Link the ES modules as supplied to the webview. The linker checks actual
// exported values, independently of TypeScript's choice of a declaration file.
// Loading source into the bundler does not evaluate module initializers.
async function checkExports(root,generated,nodes,paths) {
  const files=new Map([...nodes.values()].map(r=>[r.target,r.js]));
  const app=full(root,'app/src')+'/';
  const local=id=>id?.startsWith(app)?'app/src/'+id.slice(app.length):undefined;
  const bytes=path=>files.get(path)??generated.get(path);
  const options={cwd:root,input:paths.map(path=>full(root,nodes.get(path).target)),platform:'browser',
    treeshake:false,preserveEntrySignatures:'strict',shimMissingExports:false,
    onLog(level,log,next) {
      if (['UNRESOLVED_IMPORT','MISSING_EXPORT','AMBIGUOUS_EXTERNAL_NAMESPACES','AMBIGUOUS_NAMESPACE','IMPORT_IS_UNDEFINED'].includes(log.code)) throw Error(log.message);
      if (level==='error') next(level,log);
    },
    plugins:[{name:'current-browser-outputs',
      resolveId(id,importer) {
        let path=local(id);
        if (!path && local(importer) && id.startsWith('.')) path=posix.normalize(posix.join(posix.dirname(local(importer)),id));
        if (!path) return null;
        if (!path.startsWith('app/src/') || !/\.[cm]?[jt]s$/.test(path) || /\.d\.[cm]?ts$/.test(path) || bytes(path)==null) {
          throw Error('Browser implementation missing in current generation: '+path);
        }
        return full(root,path);
      },
      load(id) {
        const path=local(id);
        if (path) {
          const raw=bytes(path);
          if (raw==null) throw Error('Browser source missing: '+path);
          return raw.toString();
        }
        return null;
      },
    }]};
  const build=await rolldown(options);
  try { await build.generate({format:'es',exports:'auto'}); }
  finally { await build.close(); }
}

export async function checkPublishedBrowserTargets(root,generated,targets) {
  if (!targets.length) return;
  const files=new Map(targets.map(path=>[path,{target:path,js:generated.get(path)}]));
  await checkExports(root,generated,files,targets);
}

export async function browserRuntimeLinks({root,sources,roots,owners,generated,resolve,libraries,publicTypes,stylePaths=new Set(),blocked=new Set(),projections=new Map()}) {
  const entries=[...roots],nodes=new Map(),pending=new Set(entries),failures=new Map();
  for (const path of pending) {
    if (owners.has(path)) continue;
    const raw=sources.get(path), target=targetOf(path);
    if (!raw || blocked.has(path) || generated.has(target)) {
      failures.set(path,{reason:'unavailable-source'}); continue;
    }
    const source=raw.toString(),tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
    if (!stableBrowserSyntax(tree,source)) { failures.set(path,{reason:'unsupported-source'}); continue; }
    const js=clientValueSource(source),code=ts.createSourceFile(target,js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
    const runtime=code.statements.some(s=>!(ts.isExportDeclaration(s)&&!s.moduleSpecifier&&
      s.exportClause&&ts.isNamedExports(s.exportClause)&&!s.exportClause.elements.length));
    const deps=new Set(),links=Object.create(null),external=new Map(),bindings=new Map();
    const requests=new Map(),lazy=new Set();
    function collect(n) {
      const literal=moduleSpecifier(n);
      if(literal&&ts.isStringLiteralLike(literal)) {
        const key=literal.text, names=projectionRequestNames(n);
        if (!names) requests.set(key,null);
        else if (requests.get(key)!==null) requests.set(key,new Set([...(requests.get(key)??[]),...names]));
      }
      ts.forEachChild(n,collect);
    }
    collect(code);
    let failure;
    function visit(n) {
      if (failure) return;
      if (ts.isMetaProperty(n) || !browserRuntimeIdentifierAllowed(n) && !browserModeRead(n) && !functionSourceRead(n)) {
        failure={reason:'host-expression',expression:n.getText(code)}; return;
      }
      const dynamic=ts.isCallExpression(n)&&n.expression.kind===ts.SyntaxKind.ImportKeyword;
      const spec=moduleSpecifier(n);
      if (spec || dynamic) {
        if (!spec || !ts.isStringLiteralLike(spec) || n.attributes || dynamic && n.arguments.length!==1) {
          failure={reason:'unresolved-module-expression'}; return;
        }
        const dest=resolve(spec.text,path);
        if (dynamic && dest) lazy.add(dest);
        const owner=owners.get(dest),partial=projections.get(dest),requested=requests.get(spec.text);
        if (owner && generated.has(owner)) {
          links[spec.text]=ref(target,owner);
          bindings.set(spec.text,{specifier:spec.text,path:dest,target:owner});
        } else if (!owner && partial && requested?.size && [...requested].every(name=>partial.names.has(name)) && generated.has(partial.target)) {
          links[spec.text]=ref(target,partial.target);
          bindings.set(spec.text,{specifier:spec.text,path:dest,target:partial.target,names:[...requested].sort()});
        } else if (dest && sources.has(dest) && !owners.has(dest) && !blocked.has(dest)) {
          deps.add(dest);
          links[spec.text]=ref(target,targetOf(dest));
        } else {
          const pin=libraries?.pin(spec.text,path);
          if (!pin) { failure={reason:'unresolved-value-import',specifier:spec.text}; return; }
          external.set(spec.text,pin);
        }
      }
      ts.forEachChild(n,visit);
    }
    visit(code);
    if (failure) { failures.set(path,failure); continue; }
    for (const dep of deps) pending.add(dep);
    nodes.set(path,{path,target,links,runtime,lazy,dependencies:deps,external:[...external.values()],bindings:[...bindings.values()],
      js:linkClientSource(path,js,links)});
  }
  // A deferred CSS owner belongs to its async chunk. Only eager imports
  // participate in the packaged module's synchronous stylesheet metadata.
  const styled=new Set(stylePaths);
  let count;
  do {
    count=styled.size;
    for(const [path,row] of nodes) if (row.bindings.some(b=>styled.has(b.path)) ||
        [...row.dependencies].some(dep=>styled.has(dep))) styled.add(path);
  } while(count!==styled.size);
  for(const [path,row] of nodes) {
    const dependency=[...row.lazy].find(dep=>styled.has(dep));
    if(dependency){nodes.delete(path);failures.set(path,{reason:'deferred-stylesheet',dependency});}
  }
  prune(nodes,failures);
  if (!nodes.size) return {values:[],failures,originalChecks:[]};

  const overlays=new Map([...nodes].map(([p,r])=>[p,{target:r.target,declaration:r.js}]));
  const {host,options}=browserCompilerEnvironment(root,generated,overlays,{strict:false,allowJs:true,checkJs:true});
  const check=ts.createProgram([full(root,browserModeTypes),...[...nodes.values()].map(r=>full(root,r.target))],options,host);
  const untypedErrors=new Map();
  for (const [path,row] of nodes) {
    const file=check.getSourceFile(full(root,row.target));
    if (!file) throw Error('Browser checker did not load '+row.target);
    const error=check.getSemanticDiagnostics(file).find(d=>d.category===ts.DiagnosticCategory.Error);
    if (error) untypedErrors.set(path,error.code);
  }
  // Type erasure can make checkJs infer a narrower parameter type or lose a
  // recursive generic. Use the original strict TypeScript proof when all its
  // imports close over browser sources in this conversion.
  let proof=new Map();
  if (untypedErrors.size) {
    proof=inferClientDeclarations(sources,untypedErrors.keys(),(spec,path)=>{
      const origin=resolve(spec,path);
      return nodes.has(origin)?origin:undefined;
    });
    const additional=publicTypes ? inferWithPublishedTypes({root,sources,generated,libraries,...publicTypes,
      paths:[...untypedErrors.keys()].filter(p=>!proof.get(p)?.text)}) : new Map();
    for (const [path,diagnostic] of untypedErrors) {
      if (proof.get(path)?.text) nodes.get(path).checkedOriginal=true;
      else if (additional.has(path)) nodes.get(path).publishedCheck=additional.get(path);
      else { failures.set(path,{reason:'type-check',diagnostic}); nodes.delete(path); }
    }
  }
  prune(nodes,failures);
  const accepted=[];
  async function verify(paths) {
    if (!paths.length) return;
    try { await checkExports(root,generated,nodes,paths); accepted.push(...paths); }
    catch (error) {
      if (!error.errors?.length) throw error;
      if (paths.length===1) {
        failures.set(paths[0],{reason:'es-module-link',diagnostics:error.errors.map(d=>({
          code:d.code,message:String(d.message).replaceAll(full(root,'.')+'/',''),
        }))}); return;
      }
      const middle=Math.floor(paths.length/2);
      await verify(paths.slice(0,middle)); await verify(paths.slice(middle));
    }
  }
  await verify(entries.filter(path=>nodes.has(path)));
  const live=new Set(accepted);
  for (const path of live) for (const dep of nodes.get(path).dependencies) live.add(dep);
  const checked=new Set([...live].filter(path=>nodes.get(path).checkedOriginal));
  for (const path of checked) for (const dep of Object.values(proof.get(path).links)) checked.add(dep);
  return {values:[...live].map(p=>nodes.get(p)),failures,
    originalChecks:[...checked].map(path=>({path,dependencies:proof.get(path).links}))};
}

// A type-only source erases to an empty namespace. Keep that namespace when
// its checked surface exists or another emitted module actually imports it.
export function requiredBrowserValues(rows) {
  const byPath=new Map(rows.map(row=>[row.path,row]));
  const live=new Set(rows.filter(row=>row.whole||row.runtimeLinks.runtime).map(row=>row.path));
  for (const path of live) for (const dep of byPath.get(path).runtimeLinks.dependencies) if(byPath.has(dep)) live.add(dep);
  return live;
}

export function verifyRuntimeOwners(row,source,owners,libraries,projections=new Map()) {
  const provenance=row.runtimeLinks,remaining=new Set(provenance.dependencies);
  const bindings=new Map(provenance.bindings.map(b=>[b.specifier,b]));
  const pins=new Map(provenance.external.map(pin=>[pin.specifier,pin]));
  const files=new Map(provenance.dependencies.map(path=>[owners.get(path),path]));
  const tree=ts.createSourceFile(row.target,clientValueSource(source),ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const seen=new Set();
  const uses=new Map();
  function visit(n) {
    const literal=moduleSpecifier(n);
    if (literal && ts.isStringLiteralLike(literal)) {
      const binding=provenance.bindings.find(b=>b.specifier===literal.text&&b.names);
      if (binding) {
        const names=projectionRequestNames(n),provider=projections.get(binding.path);
        if (!names?.length || provider?.target!==binding.target || names.some(name=>!provider.names.has(name)))
          throw Error('Invalid partial browser import: '+row.path+' -> '+literal.text);
        if (!uses.has(literal.text)) uses.set(literal.text,new Set());
        for (const name of names) uses.get(literal.text).add(name);
      }
    }
    if (literal && ts.isStringLiteralLike(literal) && !seen.has(literal.text)) {
      const spec=literal.text,relative=row.links[spec],binding=bindings.get(spec);
      seen.add(spec);
      const target=relative && posix.normalize(posix.join(posix.dirname(row.target),relative));
      if (binding && binding.target===target && (binding.names?projections.get(binding.path)?.target===target:owners.get(binding.path)===target)) bindings.delete(spec);
      else if (target && files.has(target)) remaining.delete(files.get(target));
      else if (!relative && pins.has(spec) && isDeepStrictEqual(pins.get(spec),libraries.pin(spec,row.path))) pins.delete(spec);
      else throw Error('Unproven browser value import: '+row.path+' -> '+spec);
    }
    ts.forEachChild(n,visit);
  }
  visit(tree);
  for (const b of provenance.bindings) if (b.names&&!isDeepStrictEqual(b.names,[...(uses.get(b.specifier)??[])].sort()))
    throw Error('Projected browser import names differ: '+row.path);
  if (remaining.size||bindings.size||pins.size||Object.keys(row.links).some(key=>!seen.has(key)))
    throw Error('Browser value evidence differs: '+row.path);
}
