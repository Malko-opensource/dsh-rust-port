// Classifies every pinned source file by what the Desktop product actually loads.
// desktop: reached through static or dynamic value imports from the Desktop profile
//          (dsh-base and dsh-web-app plugin rows, their ./client surfaces, the CLI,
//          the Desktop Host, cordis and the renderer entry).
// experimental: under packages/experimental/ and not reached from that profile.
// outside: everything else.
// Usage: node tools/ship-scope.mjs <original repository>
import ts from 'typescript';
import {execFileSync} from 'node:child_process';
import {readFileSync, writeFileSync} from 'node:fs';
import {posix as path, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {root} from './convert.mjs';

export const shipScopePath = 'inventory/ship-scope.json';
const bundles = ['base', 'web-app'];
const fixedRoots = ['@deepseek-ai/dsh-desktop-host', '@deepseek-ai/dsh-base', '@deepseek-ai/dsh-web-app', '@deepseek-ai/cordis'];
const fileRoots = ['apps/cli/src/bin.ts', 'apps/cli/src/installed-bin.ts', 'apps/desktop-host/src/index.ts',
  'apps/desktop-host/src/cli.ts', 'packages/client/ui-renderer/src/client/renderer.ts'];
// The Electron main process, its preloads and its own windows are product entries too.
const shellRoots = /^apps\/desktop\/src\/(?:main\.ts|preload-[\w-]+\.ts|shared-texture\/(?:main|preload)\.ts|client\/welcome\.tsx)$/;

function isValueImport(statement) {
  if (ts.isImportDeclaration(statement)) {
    const clause = statement.importClause;
    if (!clause) return true;
    if (clause.isTypeOnly) return false;
    const list = clause.namedBindings;
    return !(!clause.name && list && ts.isNamedImports(list) && list.elements.length && list.elements.every(e => e.isTypeOnly));
  }
  return ts.isExportDeclaration(statement) && !!statement.moduleSpecifier && !statement.isTypeOnly;
}

export function shipScope(repo) {
  const baseline = JSON.parse(readFileSync(resolve(root, 'upstream/baseline.json'), 'utf8'));
  const rev = baseline.revision;
  const git = (...args) => execFileSync('git', ['-C', repo, ...args], {maxBuffer: 1 << 30}).toString();
  const files = new Set(git('ls-tree', '-r', '--name-only', rev).split('\n').filter(Boolean));
  const cache = new Map();
  const show = p => { if (!cache.has(p)) cache.set(p, git('show', `${rev}:${p}`)); return cache.get(p); };
  const packages = new Map();
  for (const p of files) {
    if (!p.endsWith('/package.json') || /(?:^|\/)(?:node_modules|tests?|fixtures)\//.test(p)) continue;
    let json; try { json = JSON.parse(show(p)); } catch { continue; }
    if (json.name) packages.set(json.name, {dir: path.dirname(p), json});
  }
  const sourceFile = base => [base, base + '.ts', base + '.tsx', base + '.mts', base + '/index.ts', base + '/index.tsx']
    .find(c => files.has(c) && /\.m?tsx?$/.test(c)) ?? null;
  function entry(pkg, sub) {
    const candidates = [];
    const spec = pkg.json.exports?.[sub];
    const target = typeof spec === 'string' ? spec : spec?.source ?? spec?.import ?? spec?.default;
    if (typeof target === 'string') candidates.push(path.join(pkg.dir, target.replace(/^\.\//, '').replace(/^lib\/types\//, 'src/')
      .replace(/^(?:dist|lib)\//, 'src/').replace(/\.(?:m?js|d\.m?ts)$/, '')));
    const name = sub === '.' ? 'index' : sub.replace(/^\.\//, '');
    candidates.push(path.join(pkg.dir, 'src', name), path.join(pkg.dir, name));
    for (const c of candidates) { const f = sourceFile(c); if (f) return f; }
    return null;
  }
  function bare(spec) {
    const m = spec.match(/^(@[^/]+\/[^/]+|[^@./][^/]*)(\/.*)?$/);
    const pkg = m && packages.get(m[1]);
    return pkg ? entry(pkg, m[2] ? '.' + m[2] : '.') : null;
  }
  const rootNames = new Set(fixedRoots);
  for (const b of bundles) {
    for (const m of show(`packages/bundle/${b}/cordis.patch.yml`).matchAll(/name:\s*'?(@[\w.-]+\/[\w./-]+?)'?\s*$/gm)) rootNames.add(m[1]);
  }
  const queue = [...fileRoots.filter(f => files.has(f)), ...[...files].filter(f => shellRoots.test(f))];
  for (const name of rootNames) {
    const main = bare(name);
    if (main) queue.push(main);
    const m = name.match(/^(@[^/]+\/[^/]+)/);
    const pkg = m && packages.get(m[1]);
    const client = pkg && pkg.json.exports?.['./client'] && entry(pkg, './client');
    if (client) queue.push(client);
  }
  const desktop = new Set();
  while (queue.length) {
    const file = queue.pop();
    if (desktop.has(file)) continue;
    desktop.add(file);
    const tree = ts.createSourceFile(file, show(file), ts.ScriptTarget.Latest, true);
    const specs = tree.statements.filter(isValueImport).map(s => s.moduleSpecifier?.text).filter(Boolean);
    const visit = node => {
      if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments[0]
        && ts.isStringLiteralLike(node.arguments[0])) specs.push(node.arguments[0].text);
      ts.forEachChild(node, visit);
    };
    visit(tree);
    for (const spec of specs) {
      const target = spec.startsWith('.') ? sourceFile(path.join(path.dirname(file), spec).replace(/\.m?js$/, '')) : bare(spec);
      if (target) queue.push(target);
    }
  }
  const experimental = [...packages.values()].filter(p => p.dir.startsWith('packages/experimental/'))
    .map(p => ({name: p.json.name, dir: p.dir, description: p.json.description ?? ''}))
    .sort((a, b) => a.dir < b.dir ? -1 : 1);
  // Package directories that own loaded code; their non-code resources ship with them.
  const dirs = [...packages.values()].map(p => p.dir).sort((a, b) => b.length - a.length);
  const owner = file => dirs.find(dir => file.startsWith(dir + '/'));
  const desktopPackages = [...new Set([...desktop].map(owner).filter(Boolean))].sort();
  return {revision: rev, profileBundles: bundles, rootPackages: rootNames.size, desktop: [...desktop].sort(), desktopPackages, experimental};
}

export function scopeOf(scope, filePath) {
  if (!scope) return 'unknown';
  scope.desktopSet ??= new Set(scope.desktop);
  if (scope.desktopSet.has(filePath)) return 'desktop';
  scope.packageDirs ??= [...scope.desktopPackages].sort((a, b) => b.length - a.length);
  const owner = scope.packageDirs.find(dir => filePath.startsWith(dir + '/'));
  if (owner && !/\.(?:[cm]?[jt]sx?)$/.test(filePath) && !/(?:^|\/)(?:tests?|__tests__|fixtures|examples?|bench)\//.test(filePath.slice(owner.length))) return 'desktop';
  if (filePath.startsWith('packages/experimental/')) return 'experimental';
  return 'outside';
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const repo = process.argv[2];
  if (!repo || process.argv.length !== 3) throw Error('usage: npm run port:scope -- <original repository>');
  const scope = shipScope(repo);
  writeFileSync(resolve(root, shipScopePath), JSON.stringify(scope, null, 1) + '\n');
  console.log(JSON.stringify({revision: scope.revision, rootPackages: scope.rootPackages, desktopFiles: scope.desktop.length,
    experimentalPackages: scope.experimental.length}, null, 2));
}
