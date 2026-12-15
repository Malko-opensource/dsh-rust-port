import {createHash} from 'node:crypto';
import semver from 'semver';
import ts from 'typescript';
import {rustString} from './contracts.mjs';

const shell = 'apps/desktop/';
export const desktopRuntimeSource = shell+'src/runtime-tree.ts';
export const desktopRuntimeCore = shell+'src/core-package-set.ts';
export const desktopRuntimeOwner = shell+'src/project-manager.ts';
export const desktopRuntimeInputs = [desktopRuntimeSource, desktopRuntimeCore, desktopRuntimeOwner];
export const desktopRuntimeTarget = 'runtime/src/desktop_release_contract.rs';
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');

function need(condition, message) {
  if (!condition) throw Error('Unrecognized native desktop release '+message);
  return condition;
}
function parse(path, bytes) {
  const file = ts.createSourceFile(path, need(bytes,path).toString(), ts.ScriptTarget.Latest, true);
  return need(!file.parseDiagnostics.length&&file,path);
}
function fn(file, name) {
  return need(file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===name)?.body,name);
}
function guards(body, values) {
  const code=body.getText().replace(/\s+/gu,' ');
  let index=0;
  for (const value of values) {
    const start=code.indexOf(value,index);
    need(start>=0,value);
    index=start+value.length;
  }
}
function corePackage(file) {
  for (const statement of file.statements) {
    if (!ts.isVariableStatement(statement)) continue;
    for (const entry of statement.declarationList.declarations) {
      if (entry.name.getText() !== 'DESKTOP_HOST_PACKAGE') continue;
      return need(entry.initializer&&ts.isStringLiteral(entry.initializer)&&entry.initializer.text,'Host package owner');
    }
  }
  throw Error('Missing Desktop Host package binding');
}
function errorText(body, ending) {
  const matching=[];
  function visit(node) {
    if (ts.isNewExpression(node)&&node.expression.getText()==='Error'&&node.arguments?.length===1) {
      const argument=node.arguments[0];
      if (ts.isStringLiteral(argument)&&argument.text.endsWith(ending)) matching.push(argument.text);
    }
    ts.forEachChild(node,visit);
  }
  visit(body);
  return need(matching.length===1&&matching[0],ending);
}

export function nativeDesktopRelease(sources, descriptor, indexBytes, archive) {
  const tree=parse(desktopRuntimeSource,sources.get(desktopRuntimeSource));
  const core=parse(desktopRuntimeCore,sources.get(desktopRuntimeCore));
  const owner=parse(desktopRuntimeOwner,sources.get(desktopRuntimeOwner));
  const read=fn(tree,'readDesktopRuntime'), verify=fn(tree,'verifyDesktopRuntime');
  const manager=owner.statements.find(s=>ts.isClassDeclaration(s)&&s.name?.text==='DesktopProjectManager');
  const apply=need(manager?.members.find(s=>s.name?.getText()==='applyRelease')?.body,'applyRelease');
  guards(apply,['this.withLock(', 'readDesktopRuntime(this.runtime.dsh)','migrateProfileSettings(this.paths.profile)',
    'createPluginProfile(this.paths.profile)','removeLinkProjections(this.paths.profile)']);
  guards(read,['value.release.version','new Set(sharedPackages.map(entry => entry.name)).size',
    'sharedPackages.find(entry => entry.name === name)?.version !== release.version']);
  guards(verify,['readDesktopRuntime(root)','parseDesktopRelease(descriptor.release)',
    'release.version !== expectedVersion','inventoryRuntimeConcurrently(root)',
    'JSON.stringify(comparable(descriptor.files)) !== JSON.stringify(comparable(actual))']);
  const relevantLoops=read.statements.filter(s=>ts.isForOfStatement(s)&&ts.isArrayLiteralExpression(s.expression)
    && s.statement.getText().includes('sharedPackages.find'));
  const loop=need(relevantLoops.length===1&&relevantLoops[0],'core package loop');
  const guard = need(ts.isBlock(loop.statement)&&loop.statement.statements.length===1&&
    ts.isIfStatement(loop.statement.statements[0])&&loop.statement.statements[0],'core package guard');
  const rejection = need(ts.isBlock(guard.thenStatement)&&guard.thenStatement.statements.length===1&&
    ts.isThrowStatement(guard.thenStatement.statements[0])&&guard.thenStatement.statements[0].expression,'package error');
  const diagnostic = need(ts.isNewExpression(rejection)&&rejection.expression.getText()==='Error'&&
    rejection.arguments?.length===1&&ts.isTemplateExpression(rejection.arguments[0])&&rejection.arguments[0],'package message');
  const message = need(diagnostic.templateSpans.length===1&&diagnostic.templateSpans[0].expression.getText()==='name'&&
    diagnostic.templateSpans[0].literal.text===''&&diagnostic.head.text,'package message placeholder');
  const declared=loop.expression.elements.map(entry=>ts.isStringLiteral(entry)?entry.text:
    need(ts.isIdentifier(entry)&&entry.text==='DESKTOP_HOST_PACKAGE','shared package name')&&corePackage(core));
  need(declared.length===2&&new Set(declared).size===2,'required core packages');
  const index=JSON.parse(indexBytes);
  const version=need(semver.valid(descriptor.version)===descriptor.version&&descriptor.version,'shell semantic version');
  for (const name of [...declared,'@deepseek-ai/dsh-app-boot']) {
    const packageRow=need(index.packages[name]?.installed&&index.packages[name],'installed '+name);
    const range=need(index.files[packageRow.manifest],'manifest '+name);
    const [offset,length]=range;
    need(Number.isSafeInteger(offset)&&Number.isSafeInteger(length)&&offset>=0&&length>0&&offset+length<=archive.length,
      'manifest byte range '+name);
    const manifest=JSON.parse(archive.subarray(offset,offset+length));
    need(manifest.name===name&&manifest.version===version,'release identity '+name);
  }
  return [
    '// Generated from the pinned Desktop resource validator and the native archive.',
    'pub(super) const RELEASE_VERSION: &str = '+rustString(version)+';',
    'pub(super) const REQUIRED_PACKAGES: &[&str] =',
    '    &['+declared.map(rustString).join(', ')+'];',
    'pub(super) const INDEX_SHA256: &str =',
    '    "'+sha256(indexBytes)+'";',
    'pub(super) const DATA_SHA256: &str =',
    '    "'+sha256(archive)+'";',
    'pub(super) const MISSING_PACKAGE_PREFIX: &str = '+rustString(message)+';',
    'pub(super) const INTEGRITY_ERROR: &str = '+rustString(errorText(verify,'integrity verification failed'))+';',
    '',
  ].join('\n');
}
