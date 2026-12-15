import ts from 'typescript';

export const dragHostSource = 'apps/desktop-host/src/file-drag.ts';
export const dragControlSource = 'apps/desktop/src/host-process.ts';
export const workspaceFilesSource = 'packages/api/workspace-files/src/index.ts';
export const workingDirectorySource = 'packages/session/working-directory/src/index.ts';

export function dragResourceContract(sources) {
  const raw = path => sources.get(path).toString();
  const tree = ts.createSourceFile(dragHostSource, raw(dragHostSource), ts.ScriptTarget.Latest, true);
  const routine = tree.statements.find(s => ts.isFunctionDeclaration(s) && s.name?.text === 'localDragResource');
  if (!routine?.body || tree.parseDiagnostics.length) throw Error('Invalid Host drag resource source');
  const methods = [];
  function visit(n) {
    if (ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression)) {
      const obj = n.expression.expression.getText(tree);
      if (obj === 'fs' || obj === 'workspaceFiles') methods.push(n.expression.name.text);
    }
    ts.forEachChild(n, visit);
  }
  visit(routine.body);
  if (methods.join('/') !== 'scopeOf/lstat/resolve/processPath/processPathFromHostPath/resolve/stat/readByteRange/readByteRange/stat')
    throw Error('Host file authorization steps changed');
  const body = routine.body.getText(tree);
  const timeouts = [...body.matchAll(/AbortSignal\.timeout\(([\d_]+)\)/g)].map(m => Number(m[1].replaceAll('_', '')));
  if (timeouts.length !== 2 || timeouts[0] !== timeouts[1] || !Number.isSafeInteger(timeouts[0]) || !timeouts[0])
    throw Error('Invalid Host drag timeout');
  const factors = /Math\.min\(([\d_]+(?: \* [\d_]+)*), info\.size - size\)/.exec(body);
  const range = factors?.[1].split(' * ').reduce((n, part) => n * Number(part.replaceAll('_', '')), 1);
  if (!Number.isSafeInteger(range) || range < 1 || !body.includes("createHash('sha256')") ||
      !body.includes('roundTrip.targetKey !== target.targetKey') || !body.includes('after?.version !== info.version || after.size !== size') ||
      !body.includes('if (size === 0) await fs.readByteRange(target, { offset: 0, length: 1 }, signal)'))
    throw Error('Unsupported Host drag read policy');
  const control = /this\.control\(\{ type: 'file-drag-resource', address \}, ([\d_]+), 'File drag authorization timed out'/.exec(raw(dragControlSource));
  if (!control) throw Error('Unsupported Host file control deadline');
  const scope = raw(workspaceFilesSource);
  const projection = /cachedSnapshot\(stored\.header, \['(\w+)'\]\)\?\.values\.(\w+)/.exec(scope);
  if (!projection || projection[1] !== projection[2] || !scope.includes('workspaceRoot: cached ?? stored.header.cwd ?? ctx.sandboxPolicy.workspaceRoot'))
    throw Error('Unsupported workspace file scope');
  const registration = /key: '(\w+)',\s*stateVersion: (\d+),\s*stateSchema: directorySchema/.exec(raw(workingDirectorySource));
  if (!registration || projection[1] !== registration[1] ||
      !raw(workingDirectorySource).includes('zod.string().min(1).refine(isAbsolute).nullable()'))
    throw Error('Unsupported directory projection');
  return ['// Generated from the pinned workspace owner, projection and Host file reader.',
    'pub const READ_TIMEOUT_MS: u64 = ' + timeouts[0] + ';',
    'pub const CONTROL_TIMEOUT_MS: u64 = ' + control[1] + ';',
    'pub const READ_RANGE: usize = ' + range + ';',
    'pub const DIRECTORY_KEY: &str = "' + registration[1] + '";',
    'pub const DIRECTORY_VERSION: u64 = ' + registration[2] + ';', ''].join('\n');
}

