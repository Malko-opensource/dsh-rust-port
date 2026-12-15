import ts from 'typescript';
import {annotateLiteralDiagnostics} from './client-literal-types.mjs';
import {browserModeTypes} from './browser-libraries.mjs';
import {inferClientDeclarations} from './client-inference.mjs';
import { posix, resolve } from 'node:path';
import {fileURLToPath} from 'node:url';
import { clientResolver, linkClientSource, moduleSpecifier } from './client-modules.mjs';

const emitOptions = {target:ts.ScriptTarget.ES2024, module:ts.ModuleKind.ESNext, removeComments:true};
const lib = ['lib.esnext.d.ts','lib.dom.d.ts','lib.dom.iterable.d.ts'];
const prefix = '/port-ui/';

export function clientValueSource(source) {
  return ts.transpileModule(source,{compilerOptions:emitOptions}).outputText;
}

// A module pulled into the renderer only for its public types may also live
// outside src/client. A bare import or a value import can run a module initializer.
export function typeOnlyClientModule(path, source) {
  const tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  return !tree.parseDiagnostics.length && ts.isExternalModule(tree) && tree.statements.every(statement =>
    ts.isTypeAliasDeclaration(statement) || ts.isInterfaceDeclaration(statement) ||
    ts.isImportDeclaration(statement) && statement.importClause?.isTypeOnly ||
    ts.isExportDeclaration(statement) && statement.isTypeOnly);
}

// Isolated declaration emit diagnoses inferred exports it cannot reconstruct.
// Public types count only when that emit and the declaration's own DOM-only
// type check both succeed. A usable JS implementation can land before them.
function emitIsolatedDeclaration(path,source) {
  return ts.transpileDeclaration(source,{fileName:path,compilerOptions:{
    ...emitOptions, declaration:true, isolatedDeclarations:true, strict:true, exactOptionalPropertyTypes:true,
  },reportDiagnostics:true});
}

export function clientDeclaration(path,source,{widenLiterals=false}={}) {
  if(/\.d\.[cm]?ts$/.test(path)){
    const file=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
    return !file.parseDiagnostics.length&&ts.isExternalModule(file)?source:undefined;
  }
  let result=emitIsolatedDeclaration(path,source);
  if (widenLiterals && result.diagnostics?.length) {
    const annotated=annotateLiteralDiagnostics(path,source,result.diagnostics);
    if (annotated) result=emitIsolatedDeclaration(path,annotated);
  }
  if (!result.diagnostics?.length) return result.outputText;
}

function inspectTree(tree, visit) {
  function inspect(node) {
    if (!visit(node)) return false;
    return ts.forEachChild(node, child => !inspect(child) || undefined) !== true;
  }
  return inspect(tree);
}

function checked(files, declaration, libraries) {
  if (!files.size) return new Set();
  const options = { ...emitOptions, lib, types:[], noEmit:true, strict:declaration, skipLibCheck:false,
    allowImportingTsExtensions:true, allowJs:!declaration, checkJs:!declaration, moduleResolution:ts.ModuleResolutionKind.Bundler };
  const host = ts.createCompilerHost(options), original = host.getSourceFile.bind(host);
  host.getSourceFile = (file,...args) => file.startsWith(prefix) ? files.get(file)?.tree : original(file,...args);
  host.resolveModuleNames = (names, importer) => names.map(name => {
    if(!importer.startsWith(prefix)) return ts.resolveModuleName(name,importer,options,ts.sys).resolvedModule;
    const row=files.get(importer);
    if(row?.external?.has(name)) return libraries.declared(name,options);
    const target = row?.deps.get(name);
    return target && {resolvedFileName:target,extension:target.endsWith('.d.ts')?ts.Extension.Dts:target.endsWith('.ts')?ts.Extension.Ts:ts.Extension.Js};
  });
  const modeTypes=fileURLToPath(new URL('../'+browserModeTypes,import.meta.url));
  const program = ts.createProgram([modeTypes,...files.keys()],options,host);
  const failed = new Set();
  for (const file of program.getSourceFiles()) {
    if (!files.has(file.fileName) || files.get(file.fileName).retained) continue;
    if (program.getSemanticDiagnostics(file).some(d => d.category === ts.DiagnosticCategory.Error)) failed.add(file.fileName);
  }
  return failed;
}

function prune(files, failed) {
  for (const file of failed) files.delete(file);
  let changed;
  do {
    changed = false;
    for (const [file,row] of files) {
      if ([...row.deps.values()].some(d => !files.has(d))) { files.delete(file); changed = true; }
    }
  } while (changed);
}

const forbidden = new Set(['require','__dirname','__filename','process','Buffer','eval','Function','Worker','SharedWorker','exports','module']);
export function browserRuntimeIdentifierAllowed(n) {
  return !ts.isIdentifier(n) || !forbidden.has(n.text);
}
export function stableBrowserSyntax(tree,source) {
  const erasedAugmentation=n=>ts.isSourceFile(n.parent) && ts.isStringLiteral(n.name) &&
    n.name.text.length>0 && !n.name.text.includes('*') &&
    n.modifiers?.some(m=>m.kind===ts.SyntaxKind.DeclareKeyword) && n.body &&
    ts.isModuleBlock(n.body) && n.body.statements.every(ts.isInterfaceDeclaration);
  return ts.isExternalModule(tree) && !tree.parseDiagnostics.length && !tree.referencedFiles.length &&
    !tree.typeReferenceDirectives.length && !tree.libReferenceDirectives.length && !tree.hasNoDefaultLib &&
    !/@ts-(?:ignore|nocheck|expect-error)\b/.test(source) &&
    inspectTree(tree,n=>!ts.isImportEqualsDeclaration(n) && (!ts.isModuleDeclaration(n)||erasedAugmentation(n)) &&
      !ts.isDecorator(n) && !(ts.isEnumDeclaration(n) && n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ConstKeyword)));
}
const localRef = (a,b) => {
  const ref = posix.relative(posix.dirname(a),b);
  return ref.startsWith('.') ? ref : './' + ref;
};

// Start with stable typed browser modules and pending presentation sources.
// The original byte streams are never executed during conversion. ECMAScript
// and declaration graphs each resolve independently and must close transitively.
export function clientValues(sources, roots, typed, packages, paths = {}, dependencies = [], adapted = new Set(), published = [], libraries) {
  const files = new Map(), declarations = new Map(), inputs = new Map();
  const actual = path => typed.get(path) ?? 'app/src/client-modules/' + path.replace(/\.ts$/,'.js');
  const retained = new Map(published.map(row=>[row.path,row]));
  const jsFile = path => prefix + (retained.has(path)?path:path.replace(/\.ts$/,'.js'));
  const declFile = path => prefix + (retained.has(path)?path:path.replace(/\.ts$/,'.d.ts'));
  const entryPaths=[...roots];
  const pool=new Set([...entryPaths,...typed.keys(),...dependencies]);
  const resolveType=clientResolver(sources,packages,paths);
  const resolveValue=(spec,importer)=>{
    const path=resolveType(spec,importer);
    if(path && (pool.has(path) || !adapted.has(path))) return path;
  };
  // A top-level external interface augmentation has no JavaScript initializer.
  // Keep it out of the public declaration graph until its merge target resolves there.
  for (const path of pool) {
    const source = sources.get(path).toString('utf8');
    // Reuse the complete TS module already checked in clientModules. Resolving
    // its declarations through an erased JS copy loses generic store actions.
    if(retained.has(path)) {
      const tree=ts.createSourceFile(jsFile(path),source,ts.ScriptTarget.Latest,true);
      const owner=retained.get(path), external=new Set((owner.external??[]).map(pin=>pin.specifier));
      const deps=new Map();
      function typedImport(n) {
        const spec=moduleSpecifier(n);
        if(spec && !external.has(spec.text)) {
          const to=resolveType(spec.text,path);
          if(!retained.has(to) || !owner.dependencies.includes(to)) throw Error('Missing published browser type '+path+' '+spec.text);
          deps.set(spec.text,jsFile(to));
        }
        ts.forEachChild(n,typedImport);
      }
      typedImport(tree);
      const row={tree,deps,external,retained:true};
      files.set(jsFile(path),row); declarations.set(declFile(path),row);
      continue;
    }
    const tree = ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
    if (!stableBrowserSyntax(tree,source)) continue;
    const js = clientValueSource(source), file = jsFile(path);
    const output = ts.createSourceFile(file,js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
    const deps = new Map(), links = Object.create(null), discovered = new Set();
    const ok = inspectTree(output, n => {
      if (ts.isMetaProperty(n) || !browserRuntimeIdentifierAllowed(n) ||
          ts.isCallExpression(n) && n.expression.kind === ts.SyntaxKind.ImportKeyword) return false;
      if (!(ts.isImportDeclaration(n) || ts.isExportDeclaration(n) && n.moduleSpecifier)) return true;
      const spec = n.moduleSpecifier.text, target = resolveValue(spec,path);
      if (!target || n.attributes) return false;
      discovered.add(target);
      deps.set(spec,jsFile(target));
      links[spec] = localRef(actual(path),actual(target));
      return true;
    });
    if (!ok) continue;
    for(const target of discovered) pool.add(target);
    const implementation = output.statements.some(s => !(ts.isExportDeclaration(s) && !s.moduleSpecifier && s.exportClause?.elements?.length === 0));
    files.set(file,{tree:output,deps});
    inputs.set(path,{path,source,js,links,implementation,target:actual(path)});
  }
  prune(files,[]);
  prune(files,checked(files,false,libraries));
  const typeInputs = new Map();
  const reachable = new Set(entryPaths.map(jsFile).filter(file=>files.has(file)));
  for (const file of reachable) for (const dep of files.get(file).deps.values()) reachable.add(dep);
  const typeRoots = new Set([...inputs.keys()].filter(path => reachable.has(jsFile(path)) && !typed.has(path)));
  const pendingTypes = new Set(typeRoots);
  let inferred;
  const proof = new Set();
  const typeTarget = path => typed.has(path) || typeRoots.has(path) ? actual(path) : 'app/src/client-types/' + path.replace(/\.ts$/,'.js');
  for (const path of pendingTypes) {
    if(retained.has(path)) continue;
    const source = sources.get(path).toString('utf8');
    if (/@ts-(?:ignore|nocheck|expect-error)\b|^\s*\/\/\/\s*<reference/m.test(source)) continue;
    let declaration = clientDeclaration(path,source);
    let inferredDeclaration = false;
    if (!declaration) {
      inferred ??= inferClientDeclarations(sources, typeRoots, resolveType);
      declaration = inferred.get(path)?.text;
      if (!declaration) continue;
      inferredDeclaration = true;
    }
    const file = declFile(path), deps = new Map(), links = Object.create(null), references = [];
    const tree = ts.createSourceFile(file,declaration,ts.ScriptTarget.Latest,true);
    if (!ts.isExternalModule(tree) || !inspectTree(tree,n => {
      if (ts.isModuleDeclaration(n)) return false;
      const spec = ts.isImportDeclaration(n) || ts.isExportDeclaration(n) ? n.moduleSpecifier :
        ts.isImportTypeNode(n) ? n.argument.literal : undefined;
      if (!spec) return true;
      const target = resolveType(spec.text,path);
      if (!target) return false;
      deps.set(spec.text,declFile(target));
      links[spec.text] = localRef(typeTarget(path),typeTarget(target));
      references.push(target);
      return true;
    })) continue;
    declarations.set(file,{tree,deps});
    typeInputs.set(path,{declaration:linkClientSource(path,declaration,links),typeLinks:links,references,inferredDeclaration});
    for (const target of references) pendingTypes.add(target);
  }
  prune(declarations,[]);
  prune(declarations,checked(declarations,true,libraries));
  const values = [], supportingTypes = [], liveTypes = new Set();
  const requiredFiles = new Set([...typeRoots].filter(path =>
    inputs.get(path).implementation || declarations.has(declFile(path))).map(jsFile));
  for (const file of requiredFiles) for (const dep of files.get(file).deps.values()) requiredFiles.add(dep);
  for (const path of typeRoots) {
    const row = inputs.get(path);
    const whole = declarations.has(declFile(path));
    if (!requiredFiles.has(jsFile(path))) continue;
    values.push({path,target:row.target,links:row.links,js:linkClientSource(path,row.js,row.links),whole,
      ...(whole && typeInputs.get(path))});
    if (whole) liveTypes.add(path);
  }
  for (const path of liveTypes) {
    if(retained.has(path)) continue;
    const info = typeInputs.get(path);
    if (info.inferredDeclaration) proof.add(path);
    for (const target of info.references) liveTypes.add(target);
    if (!typed.has(path) && !typeRoots.has(path)) {
      supportingTypes.push({path,...info,target:typeTarget(path).replace(/\.js$/,'.d.ts')});
    }
  }
  for (const path of proof) {
    const entry = inferred.get(path);
    if (!entry) throw Error('Missing dependency of inferred client declaration: ' + path);
    for (const dependency of Object.values(entry.links)) proof.add(dependency);
  }
  const inferenceSources = [...proof].map(path => ({path,dependencies:inferred.get(path).links}));
  return {values,supportingTypes,inferenceSources};
}

// Compile the published graph through its real paths as well as through the
// source compiler's in-memory resolver. Neither pass executes product code.
export async function compileClientEntries(manifest, root) {
  const { build } = await import('vite');
  const paths = [browserModeTypes,...manifest.client.map(row => row.target),...(manifest.pageTypeGraph?.targets ?? []),...(manifest.localeGraph?.targets ?? []),'tools/ui-test/locale-keys.ts',...manifest.browserValues.filter(row => row.whole).map(row => row.declarationTarget)];
  const program = ts.createProgram([...new Set(paths)].map(path => resolve(root,path)),{
    noEmit:true,strict:true,types:[],lib,allowImportingTsExtensions:true,
    module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,target:ts.ScriptTarget.ES2024,
  });
  const errors = ts.getPreEmitDiagnostics(program).filter(d => d.category === ts.DiagnosticCategory.Error);
  if (errors.length) throw Error(ts.formatDiagnostics(errors,{
    getCanonicalFileName:name=>name,getCurrentDirectory:()=>root,getNewLine:()=>'\n',
  }));
  const entries = manifest.browserValues.map(row => resolve(root,row.target));
  if (entries.length) await build({root,configFile:false,logLevel:'error',build:{
    write:false,minify:false,rolldownOptions:{input:entries,treeshake:false,preserveEntrySignatures:'strict'},
  }});
}
