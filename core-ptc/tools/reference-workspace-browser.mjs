import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {realpath as realpathCallback, readFileSync} from 'node:fs';
import {lstat, readdir, stat} from 'node:fs/promises';
import {homedir} from 'node:os';
import * as path from 'node:path';
import {pathToFileURL} from 'node:url';
import {promisify} from 'node:util';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {referenceBytes} from './reference-values.mjs';

// Load the exact method bodies without activating unrelated Cordis services, decorators or config.
function methods(entries, file, owner, names, context) {
  const bytes = referenceBytes(entries.find(row => row.path === file));
  const source = ts.createSourceFile(file, bytes.toString('utf8'), ts.ScriptTarget.Latest, true);
  const cls = source.statements.find(node => ts.isClassDeclaration(node) && node.name?.text === owner);
  const printer = ts.createPrinter();
  const definitions = names.map(name => {
    const node = cls.members.find(member => ts.isMethodDeclaration(member) && member.name.getText(source) === name);
    assert.ok(node?.body, owner + '.' + name);
    const modifiers = ts.getModifiers(node)?.filter(modifier => modifier.kind === ts.SyntaxKind.AsyncKeyword);
    const method = ts.factory.updateMethodDeclaration(node, modifiers, node.asteriskToken,
      node.name, node.questionToken, node.typeParameters, node.parameters, node.type, node.body);
    return printer.printNode(ts.EmitHint.Unspecified, method, source);
  });
  const code = '(class {\n' + definitions.join('\n') + '\n}).prototype';
  return runInNewContext(ts.transpileModule(code, {
    compilerOptions: {target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None, moduleDetection: ts.ModuleDetectionKind.Legacy},
  }).outputText, context, {filename: file});
}

// Only the subprocess host is supplied here. The original selects arguments, streams
// NUL records, terminates the process at its file limit and classifies its real exit.
function spawnProcess({argv, cwd, signal, stdio}) {
  const child = spawn(argv[0], argv.slice(1), {cwd, signal, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true});
  let tail = Buffer.alloc(0);
  child.stderr.on('data', chunk => { tail = Buffer.concat([tail, chunk]).subarray(-stdio.stderr.maxBytes); });
  const exited = new Promise(resolve => child.once('close', (exitCode, signal) => resolve({exitCode, signal})));
  const done = Promise.race([exited, new Promise((_, reject) => child.once('error', reject))]);
  return {
    stdout: child.stdout, done, waitForExit: () => exited, terminate: () => child.kill(),
    collected: {stderr: {readFrom: () => ({text: tail.toString('utf8')})}},
  };
}

export function workspaceBrowserReference(workspace, executable) {
  const manifest = JSON.parse(readFileSync(new URL('../upstream/translated.json', import.meta.url), 'utf8'));
  assert.equal(manifest.revision, '841f76d3c51966375ebed9b25512ebce4ac02079');
  const entries = [...manifest.adapted, ...manifest.errorModules];
  const fsio = 'packages/fs/fs-local/src/fsio.ts';
  const api = 'packages/api/workspace-files/src/index.ts';
  const context = {
    ...path, pathToFileURL, process, URL, Error, AbortController, AbortSignal, setTimeout, clearTimeout,
    realpathCallback, promisify, homedir, lstat, readdir, stat,
    resolveRgPath: async () => executable,
    fsErrorFromErrno: (_operation, _name, error) => error,
  };
  evaluateDeclarations(entries, {
    'packages/util/brand/src/index.ts': ['brandString'],
    'packages/util/error/src/index.ts': ['HarnessError'],
    'packages/typert/protocol/src/remote-error.ts': ['RemoteError'],
    'packages/fs/fs/src/types.ts': ['FsError'],
    [fsio]: ['realpath', 'isENOENT', 'isENOTDIR', 'throwIfAborted', 'expandHomePrefix', 'localDisplayPath',
      'resolveLocalTarget', 'versionOf', 'pathType', 'pathLinkType', 'probeStats', 'probe', 'probeNoFollow',
      'resolveListedChildTarget', 'listDirectory'],
    'packages/util/ripgrep/src/index.ts': ['spawnRipgrep', 'readRipgrepLines'],
    'packages/api/workspace-files/src/descent.ts': ['workspaceDescent'],
    'packages/api/workspace-files/src/search.ts': ['VCS_NAMES', 'exclusion', 'searchWorkspace'],
    [api]: ['workspacePathOf', 'directoryEntry'],
  }, context);
  const fs = Object.create(methods(entries, 'packages/fs/fs-local/src/index.ts', 'LocalFileSystem',
    ['resolve', 'lstat', 'stat', 'processPath', 'fileUrl', 'contains', 'listDir'], context));
  fs.config = {cwd: workspace};
  const service = Object.create(methods(entries, api, 'WorkspaceFiles', ['list', 'search', 'inspect', 'confine'], context));
  service.ctx = {fs, get: name => name === 'subprocess' ? {spawn: spawnProcess} : undefined};
  return async item => {
    service.config = {maxEntries: item.maxEntries, search: item.limits};
    const scope = {sessionId: 'browser-parity', workspaceRoot: workspace};
    const result = await service[item.kind](scope, item.kind === 'list' ? item.path : item.request, new AbortController().signal);
    // Copy cross-realm arrays/objects through the same JSON boundary as the native probe.
    return JSON.parse(JSON.stringify(result));
  };
}
