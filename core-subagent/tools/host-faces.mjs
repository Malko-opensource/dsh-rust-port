import ts from 'typescript';
import {posix} from 'node:path';

const preset = 'packages/client/tsdown.client.ts';
export const isBuildConfig = path => /\/tsdown\.config\.[cm]?ts$/.test(path);
export function hostRoleInput(path, packageRoots) {
  const start = path.indexOf('/src/');
  if (start<0 || !packageRoots.has(path.slice(0,start))) return false;
  return !path.slice(start+5).startsWith('client/') && /\.[cm]?[jt]sx?$/.test(path);
}

function tree(path, raw) {
  return ts.createSourceFile(path,raw.toString('utf8'),ts.ScriptTarget.Latest,true);
}
function hostEntries(path, raw, paths) {
  const source = tree(path,raw), dir = posix.dirname(path);
  const factories = new Set(), entries = new Set();
  for (const stmt of source.statements) {
    if (!ts.isImportDeclaration(stmt) || stmt.importClause?.isTypeOnly || !ts.isStringLiteral(stmt.moduleSpecifier) ||
        posix.join(dir,stmt.moduleSpecifier.text) !== preset) continue;
    const names = stmt.importClause?.namedBindings;
    if (!names || !ts.isNamedImports(names)) continue;
    for (const imp of names.elements)
      if (!imp.isTypeOnly && (imp.propertyName ?? imp.name).text === 'clientBundle') factories.add(imp.name.text);
  }
  if (!factories.size) return entries;
  const published=source.statements.filter(s=>ts.isExportAssignment(s) && !s.isExportEquals).map(s=>s.expression);
  const initializers=[...published];
  const bindings=source.statements.filter(s=>ts.isVariableStatement(s) && (s.declarationList.flags & ts.NodeFlags.Const))
    .flatMap(s=>[...s.declarationList.declarations]).filter(d=>ts.isIdentifier(d.name) && d.initializer &&
      ts.isCallExpression(d.initializer) && ts.isIdentifier(d.initializer.expression) && factories.has(d.initializer.expression.text));
  if (bindings.length) {
    // Some packages wrap the preset's result in defineConfig. Resolve the binding
    // used by the published expression, including shadowing in nested callbacks.
    const options={noResolve:true,noLib:true};
    const host=ts.createCompilerHost(options);
    host.getSourceFile = file => file===path ? source : undefined;
    const checker=ts.createProgram([path],options,host).getTypeChecker();
    const uses=new Set();
    const visit=n=>{
      if (ts.isTypeNode(n)) return;
      if (ts.isIdentifier(n) && (published.includes(n) || ts.isCallExpression(n.parent) && n.parent.expression===n))
        uses.add(checker.getSymbolAtLocation(n));
      ts.forEachChild(n,visit);
    };
    published.forEach(visit);
    for (const d of bindings) {
      const symbol=checker.getSymbolAtLocation(d.name);
      if (symbol && uses.has(symbol)) initializers.push(d.initializer);
    }
  }
  for (const call of initializers) {
    if (!call || !ts.isCallExpression(call) || !ts.isIdentifier(call.expression) || !factories.has(call.expression.text)) continue;
    if (call.arguments[0]?.getText(source) !== 'import.meta.dirname' || !call.arguments[1] || !ts.isArrayLiteralExpression(call.arguments[1]))
      throw Error('Unsupported host entry list: '+path);
    for (const item of call.arguments[1].elements) {
      if (!ts.isStringLiteral(item)) throw Error('Nonliteral host entry: '+path);
      const rel = item.text;
      const matches = rel.startsWith('src/') ? [posix.join(dir,rel)] :
        rel.startsWith('lib/types/') && rel.endsWith('.js')
          ? ['.ts','.tsx'].map(ext=>posix.join(dir,'src',rel.slice(10,-3)+ext)) : [];
      const found = matches.filter(p=>paths.has(p));
      if (found.length !== 1) throw Error('Cannot resolve host entry '+rel+' from '+path);
      entries.add(found[0]);
    }
  }
  return entries;
}

export function hostRoles(inputs, paths, entries = new Map()) {
  const roles = new Map(entries);
  for (const [config, raw] of inputs) {
    if (!isBuildConfig(config)) continue;
    for (const entry of hostEntries(config,raw,paths)) roles.set(entry,{config,entry});
  }
  for (const [path,role] of roles) {
    const root = posix.dirname(role.config)+'/src/';
    const raw = inputs.get(path);
    if (!raw) continue;
    const edges = ts.preProcessFile(raw.toString('utf8'),true,true).importedFiles;
    for (const {fileName:spec} of edges) {
      if (!spec.startsWith('.')) continue;
      const base = posix.join(posix.dirname(path),spec);
      if (!base.startsWith(root) || base.startsWith(root+'client/')) continue;
      const target = [base,base.replace(/\.js$/,'.ts'),base+'.ts',base+'/index.ts'].find(p=>paths.has(p));
      if (target && !roles.has(target) && /\.[cm]?[jt]sx?$/.test(target)) roles.set(target,{...role,from:path});
    }
  }
  return roles;
}

// A host-side plugin with an intentionally empty apply is still an activatable
// plugin. A namespace with no exports is a loadable module, but has no apply.
export function plainHostFace(path,raw) {
  const source=tree(path,raw);
  if (source.parseDiagnostics.length || !ts.isExternalModule(source)) return;
  let apply = false;
  for (const stmt of source.statements) {
    if (ts.isExportDeclaration(stmt) && !stmt.isTypeOnly && !stmt.moduleSpecifier &&
        stmt.exportClause && ts.isNamedExports(stmt.exportClause) && !stmt.exportClause.elements.length) continue;
    if (ts.isImportDeclaration(stmt) && stmt.importClause?.isTypeOnly) continue;
    if (!ts.isFunctionDeclaration(stmt) || stmt.name?.text !== 'apply' || stmt.parameters.length ||
        stmt.typeParameters || stmt.asteriskToken || !stmt.body || stmt.body.statements.length ||
        stmt.type && stmt.type.kind !== ts.SyntaxKind.VoidKeyword ||
        stmt.modifiers?.length !== 1 || stmt.modifiers[0].kind !== ts.SyntaxKind.ExportKeyword || apply) return;
    apply = true;
  }
  return apply ? 'plugin' : 'namespace';
}

export function nativeHostFaces(rows) {
  const code = ['// Generated from the complete host entry bodies.',
    '#[derive(Clone, Copy)]','pub enum HostFace { Plugin(fn()), Namespace }',
    'pub fn lookup(specifier: &str) -> Option<HostFace> {','    match specifier {'];
  for (const row of rows) code.push('        '+JSON.stringify(row.specifier)+' => Some(HostFace::'+
    (row.face==='plugin'?'Plugin('+row.module+'::apply)':'Namespace')+'),');
  code.push('        _ => None,','    }','}');
  for (const row of rows.filter(r=>r.face==='plugin')) code.push('mod '+row.module+' { pub(super) fn apply() {} }');
  return code.join('\n')+'\n';
}

export function erasedHostFace(path,raw) {
  const source=tree(path,raw);
  if (source.parseDiagnostics.length || !ts.isExternalModule(source)) return;
  let declared=false,publicTypes=false;
  for (const s of source.statements) {
    if (ts.isTypeAliasDeclaration(s) || ts.isInterfaceDeclaration(s)) {
      declared=true;
      if (s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)) publicTypes=true;
    } else if (ts.isExportDeclaration(s) && (s.isTypeOnly || s.exportClause && ts.isNamedExports(s.exportClause) &&
      s.exportClause.elements.length && s.exportClause.elements.every(e=>e.isTypeOnly))) {
      declared=true; publicTypes=true;
    } else if (ts.isImportDeclaration(s) && (s.importClause?.isTypeOnly ||
      !s.importClause?.name && s.importClause?.namedBindings && ts.isNamedImports(s.importClause.namedBindings) &&
      s.importClause.namedBindings.elements.length && s.importClause.namedBindings.elements.every(e=>e.isTypeOnly))) {
      declared=true;
    } else if (ts.isFunctionDeclaration(s)) {
      if (plainHostFace(path,s.getText(source))!=='plugin') return;
    } else if (ts.isEmptyStatement(s) || ts.isExportDeclaration(s) &&
      !s.moduleSpecifier && s.exportClause && ts.isNamedExports(s.exportClause) && !s.exportClause.elements.length) {
      continue;
    } else return;
  }
  if (!declared) return;
  const emitted=ts.transpileModule(source.text,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}});
  const face=plainHostFace(path+'.js',emitted.outputText);
  if (face) return {face,publicTypes};
}
