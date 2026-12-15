import ts from 'typescript';
import { readFileSync } from 'node:fs';
const policy = JSON.parse(readFileSync(new URL('./local-watch-chokidar.json', import.meta.url)));

export const localWatchSources = ['packages/fs/fs-local/src/index.ts', 'packages/fs/fs-local/package.json'];
export const localWatchTarget = 'runtime/src/local_watch/contract.rs';

export function localWatchContract(sources, upstreamLock) {
  const source = ts.createSourceFile(localWatchSources[0], sources.get(localWatchSources[0]).toString(), ts.ScriptTarget.Latest, true);
  const fail = detail => { throw new Error('Unsupported fs-local.watch ' + detail); };
  const version = JSON.parse(sources.get(localWatchSources[1]).toString()).dependencies.chokidar;
  if (version !== policy.version || source.parseDiagnostics.length) fail('input');
  if (!upstreamLock?.includes('\n  chokidar@' + version + ':\n    resolution: {integrity: ' + policy.integrity + '}\n')) {
    fail('locked Chokidar integrity');
  }
  const owner = source.statements.find(n => ts.isClassDeclaration(n) && n.name.text === 'LocalFileSystem');
  const watch = owner?.members.find(n => n.name?.text === 'watch');
  const lines = watch?.body?.statements;
  if (lines?.length !== 9) fail('lifecycle');
  const expression = statement => statement.declarationList?.declarations[0]?.initializer;
  const compact = node => node?.getText(source).replace(/\s+/g, '');
  if (compact(lines[0]) !== 'signal.throwIfAborted()' || compact(lines[3]) !== compact(lines[0]) ||
      compact(expression(lines[1])) !== 'resolve(this.processPath(target))' ||
      compact(expression(lines[2])) !== "(awaitthis.stat(target,signal))?.type==='directory'" ||
      compact(lines[7]) !== "watcher.on('error',(error)=>{changed(errorinstanceofError?error:newError(String(error)))})" ||
      compact(lines[8]) !== "try{awaitonce(watcher,'ready',{signal})return()=>watcher.close()}catch(error){awaitwatcher.close()throwerror}") fail('acquisition or release');
  const creation = expression(lines[5]);
  if (creation?.expression?.text !== 'watch' || creation.arguments[0]?.text !== 'root') fail('watch root');
  const options = new Map(creation.arguments[1].properties.map(p => [p.name.text, p.initializer]));
  if (options.size !== 3 || compact(options.get('ignoreInitial')) !== 'true' || compact(options.get('depth')) !== '0') fail('options');
  const identifiers = new Map([['path', 'path'], ['dirname(path)', 'path.parent().unwrap_or(path)'],
    ['root', 'root'], ['directory', 'directory'], ['resolve(entry)', 'entry']]);
  function lower(node, precedence = 0) {
    const mapped = identifiers.get(compact(node));
    if (mapped) return mapped;
    if (ts.isConditionalExpression(node)) return 'if ' + lower(node.condition) + ' { ' + lower(node.whenTrue) + ' } else { ' + lower(node.whenFalse) + ' }';
    if (ts.isPrefixUnaryExpression(node) && node.operator === ts.SyntaxKind.ExclamationToken) return '!' + lower(node.operand, 4);
    if (ts.isBinaryExpression(node)) {
      const op = { '!==': '!=', '===': '==', '&&': '&&', '||': '||' }[node.operatorToken.getText(source)];
      if (op) {
        const level = { '||': 1, '&&': 2, '==': 3, '!=': 3 }[op];
        const expr = lower(node.left, level) + ' ' + op + ' ' + lower(node.right, level + 1);
        return level < precedence ? '(' + expr + ')' : expr;
      }
    }
    fail(node?.getText(source));
  }
  const dispatch = lines[6].expression;
  const branch = dispatch?.arguments?.[1]?.body?.statements[0];
  if (compact(dispatch.expression) !== 'watcher.on' || dispatch.arguments[0].text !== 'all' ||
      !ts.isIfStatement(branch) || compact(branch.thenStatement) !== 'changed()') fail('event dispatch');
  return [
    '// Generated from LocalFileSystem.watch, using chokidar ' + version + '.',
    'use std::path::Path;', '',
    '#[cfg(windows)]', 'pub(super) const POLL_MODE: &str = ' + JSON.stringify(policy.usePolling) + ';',
    '#[cfg(windows)]', 'pub(super) const POLL_INTERVAL: &str = ' + JSON.stringify(policy.intervalEnv) + ';',
    '#[cfg(windows)]', 'pub(super) const INTERVAL_MS: u32 = ' + policy.interval + ';',
    '#[cfg(windows)]', 'pub(super) const BINARY_INTERVAL_MS: u32 = ' + policy.binaryInterval + ';',
    '#[cfg(windows)]', 'pub(super) const BINARY_EXTENSIONS: &[&str] = &[', ...policy.binaryExtensions.map(x => '    ' + JSON.stringify(x) + ','), '];', '',
    'pub(super) fn root(path: &Path, directory: bool) -> &Path {', '    ' + lower(expression(lines[4])), '}', '',
    'pub(super) fn ignored(directory: bool, root: &Path, path: &Path, entry: &Path) -> bool {', '    ' + lower(options.get('ignored').body), '}', '',
    'pub(super) fn notify(directory: bool, path: &Path, entry: &Path) -> bool {', '    ' + lower(branch.expression), '}', '',
  ].join('\n');
}
