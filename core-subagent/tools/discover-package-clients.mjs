import ts from 'typescript';
import {createHash} from 'node:crypto';
import {posix} from 'node:path';

export const clientBuildPreset='packages/client/tsdown.client.ts';
const strings=value=>Array.isArray(value)&&value.every(v=>typeof v==='string');
function bundleEntry(raw) {
  const file=ts.createSourceFile(clientBuildPreset,raw.toString(),ts.ScriptTarget.Latest,true);
  const fn=file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text==='clientBundle');
  if (file.parseDiagnostics.length || !fn?.body) return;
  const result=fn.body.statements.find(ts.isReturnStatement)?.expression;
  if (!result||!ts.isArrowFunction(result)||!ts.isBlock(result.body)) return;
  const bindings=result.body.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]);
  const client=bindings.find(d=>ts.isIdentifier(d.name)&&d.name.text==='client')?.initializer;
  if (!client||!ts.isCallExpression(client)||client.expression.getText(file)!=='clientConfig') return;
  const used=client.arguments[2];
  if (!used||!ts.isIdentifier(used)) return;
  const expr=bindings.find(d=>ts.isIdentifier(d.name)&&d.name.text===used.text)?.initializer;
  if (!expr||!ts.isConditionalExpression(expr)||!ts.isBinaryExpression(expr.condition)||
    expr.condition.operatorToken.kind!==ts.SyntaxKind.EqualsEqualsEqualsToken||expr.condition.left.getText(file)!=='face'||
    expr.condition.right.getText(file)!=='undefined'||!ts.isStringLiteral(expr.whenTrue)||!ts.isStringLiteral(expr.whenFalse)) return;
  const source=expr.whenTrue.text,compiled=expr.whenFalse.text;
  if (!/^src\/(?:[\w-]+\/)*[\w-]+\.ts$/.test(source)||compiled!=='lib/types/'+source.slice(4,-3)+'.js') return;
  return {source,compiled};
}

// These three original bodies route the combined/host/client build phases and
// set the Node output directory, module format, and entry filenames. Changes
// require rechecking the mapping before a Host can activate a discovered row.
export function standardHostBundle(raw) {
  if (!raw) return false;
  const file=ts.createSourceFile(clientBuildPreset,raw.toString(),ts.ScriptTarget.Latest,true);
  if (file.parseDiagnostics.length) return false;
  const printed=[],printer=ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed});
  for (const name of ['clientBundle','clientLibraryConfig','buildFace']) {
    const matches=file.statements.filter(n=>ts.isFunctionDeclaration(n) && n.name?.text===name);
    if (matches.length!==1) return false;
    printed.push(printer.printNode(ts.EmitHint.Unspecified,matches[0],file));
  }
  return createHash('sha256').update(printed.join('\n')).digest('hex')===
    '75732631489e4686e9a20bd5ea3f882fcf5a656c8fde538500a3960f5943f88a';
}

export function ordinaryBundleEntries(path,raw) {
  const file=ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
  if (file.parseDiagnostics.length||file.statements.length!==2) return false;
  const [imp,exported]=file.statements;
  if (!ts.isImportDeclaration(imp)||imp.attributes||imp.importClause?.isTypeOnly||imp.importClause?.name||
      !ts.isStringLiteral(imp.moduleSpecifier)||posix.join(posix.dirname(path),imp.moduleSpecifier.text)!==clientBuildPreset) return false;
  const names=imp.importClause?.namedBindings;
  if (!names||!ts.isNamedImports(names)||names.elements.length!==1) return false;
  const binding=names.elements[0];
  if (binding.isTypeOnly||(binding.propertyName??binding.name).text!=='clientBundle') return false;
  if (!ts.isExportAssignment(exported)||exported.isExportEquals||!ts.isCallExpression(exported.expression)) return false;
  const call=exported.expression,args=call.arguments;
  if (call.expression.getText(file)!==binding.name.text||args.length<2||args.length>3||args[0].getText(file)!=='import.meta.dirname'||
      !ts.isArrayLiteralExpression(args[1])||!args[1].elements.every(ts.isStringLiteral)) return false;
  if (args.length===3 && !(ts.isObjectLiteralExpression(args[2]) && args[2].properties.every(p=>
    ts.isPropertyAssignment(p) && p.name.getText(file)==='hostPhase' &&
    [ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.TrueKeyword].includes(p.initializer.kind)))) return;
  return args[1].elements.map(item=>item.text);
}

// clientLibraryConfig emits the package root under lib. Source JavaScript is
// also a valid tsdown entry; its type-only package export can belong to a
// completely different (browser) entry. Only the default runtime export counts.
export function selectedBundleHost(dir, entries, pkg, host) {
  if (!host || host.specifier!==pkg.name) return null;
  const root=pkg.exports?.['.'];
  if (typeof root!=='string' && (!root || typeof root!=='object' || Array.isArray(root) ||
      Object.keys(root).some(k=>!['types','default'].includes(k)))) return null;
  if ((root.default??root)!=='./lib/index.js') return null;
  const owners=entries.filter(p=>posix.basename(p)==='index.js');
  if (owners.length!==1) return null;
  const source=owners[0]==='src/index.js' ? 'src/index.js'
    : owners[0]==='lib/types/index.js' ? 'src/index.ts' : undefined;
  return source && host.path===dir+'/'+source ? host.path : null;
}

// A client can be loaded from a supplied boot manifest as soon as its web
// implementation exists. A native profile can select it automatically only
// when the host face was also translated.
export function discoverPackageClients({resources,builds,preset,complete,hosts,already=new Set()}) {
  const entry=bundleEntry(preset);
  if (!entry) throw Error('Unknown upstream client build entry selection');
  const trustedBuild=standardHostBundle(preset);
  const found=[],ids=new Set(already),hostById=new Map(hosts.map(h=>[h.specifier,h]));
  for(const [config,raw] of builds){
    const entries=ordinaryBundleEntries(config,raw);
    if (!entries) continue;
    const dir=posix.dirname(config),manifest=dir+'/package.json',bytes=resources.get(manifest)?.raw;
    if(!bytes)continue;
    const pkg=JSON.parse(bytes),meta=pkg.dsh?.client,face=pkg.exports?.['./client'];
    if(!pkg.name||already.has(pkg.name)||meta?.platform!=='web'||!face||
       face.types!=='./'+entry.compiled.replace(/\.js$/,'.d.ts')||face.default!=='./lib/client.js')continue;
    if(Object.keys(meta).some(k=>!['platform','inject','immediately','external'].includes(k))||
      meta.inject!==undefined&&!strings(meta.inject)||meta.external!==undefined&&!strings(meta.external)||
      meta.immediately!==undefined&&typeof meta.immediately!=='boolean')continue;
    const path=dir+'/'+entry.source,target=complete.get(path);
    if(!target||!target.startsWith('app/src/')||!(/\.[jt]s$/.test(target))||target.endsWith('.d.ts'))continue;
    if(ids.has(pkg.name))throw Error('Duplicate generated package client '+pkg.name);
    ids.add(pkg.name);
    const host=hostById.get(pkg.name);
    found.push({id:pkg.name,manifest,config,path,target,host:trustedBuild?selectedBundleHost(dir,entries,pkg,host):null,
      ...Object.fromEntries(['inject','immediately','external'].filter(k=>meta[k]!==undefined).map(k=>[k,meta[k]]))});
  }
  return found;
}
