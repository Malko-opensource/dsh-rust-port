import ts from 'typescript';

export const workspaceSearchSources = [
  'packages/api/workspace-files/src/index.ts', 'packages/api/workspace-files/src/search.ts',
  'packages/util/ripgrep/src/index.ts', 'packages/util/ripgrep/package.json',
  'packages/subprocess/subprocess/src/index.ts', 'packages/subprocess/subprocess/src/types.ts',
  'packages/subprocess/subprocess-local/src/spawn-runner.ts',
];
export const workspaceSearchTarget = 'runtime/src/workspace_files/search_contract.rs';

export function workspaceSearchContract(sources, lock) {
  const [api, search, rg, manifest, subprocess, types, runner] = workspaceSearchSources.map(p => sources.get(p).toString());
  const need = (ok, message) => { if (!ok) throw Error('Unsupported workspace search ' + message); };
  const match = (str, re) => { const m = re.exec(str); need(m, re.source); return m[1]; };
  const version = JSON.parse(manifest).dependencies['@vscode/ripgrep']?.replace(/^\^/,'');
  need(version === '1.18.0' && lock.includes("'@vscode/ripgrep@" + version + "':"), 'ripgrep lock');
  const importer = match(lock,/\n  packages\/util\/ripgrep:\n([\s\S]+?)\n\n/);
  need(importer.includes("'@vscode/ripgrep':\n        specifier: ^" + version + "\n        version: " + version), 'ripgrep importer');
  const errno = [...match(runner,/const WINDOWS_SPAWN_ERROR_CODES = new Map<number, string>\(\[([\s\S]+?)\]\)/).matchAll(/\[(\d+), '([A-Z]+)'\]/g)];
  const detail = match(runner,/const NODE_SPAWN_DETAIL_CODES = new Set\(\[([^\]]+)\]/).match(/'[A-Z]+'/g).map(s=>s.slice(1,-1));
  need(errno.length && detail.every(k=>errno.some(e=>e[2]===k)) && runner.includes("return nodeSpawnError('spawn', code)"), 'spawn errno');
  const tree = ts.createSourceFile('search.ts',search,ts.ScriptTarget.Latest,true);
  const array = tree.statements.flatMap(n => n.declarationList?.declarations ?? []).find(n => n.name.text === 'VCS_NAMES').initializer.elements;
  need(array.every(ts.isStringLiteral), 'VCS exclusions');
  const vars = {
    MAX_RESULTS:'maxResults', MAX_ENTRIES:'maxEntries', GRACE_MS:'graceMs', TIMEOUT_MS:'timeoutMs', STDERR_MAX_BYTES:'stderrMaxBytes',
  };
  const defaults = match(api,/search: z\.object\(\{([\s\S]*?)\n    \}\)/);
  const limits = Object.entries(vars).map(([rust,js]) => {
    const expression = match(defaults,new RegExp(js + ': ([^\\n]+)'));
    need(expression.includes('.step(1).min(1)') && (!js.endsWith('Ms') || expression.includes('.max(2147483647)')), js);
    return 'pub const ' + rust + ': f64 = ' + match(expression,/\.default\((\d+)\)/) + '.0;';
  });
  need(api.includes('const query = request.query.trim()') && api.includes('cwd: this.ctx.fs.processPath(root)'), 'root and query');
  need(search.includes("const byPath = spec.query.includes('/')") && search.includes('if (listed === spec.maxEntries) return false') &&
    search.includes("admit(path.slice(0, end), 'directory')") && search.includes('truncated: matches.length > spec.maxResults') &&
    search.includes('incomplete: stopped || outcome.exitCode === 2'), 'admission and caps');
  const base = match(search,/argv: \[\s*((?:'[^']+',\s*)+)/).match(/'[^']+'/g).map(v=>v.slice(1,-1));
  const arg = match(rg,/argv: \[executable, '([^']+)', \.\.\.spec.argv\]/);
  need(search.includes("respectGitignore ? [] : ['--no-ignore']") && search.includes("includeHidden ? ['--hidden'] : []") &&
    search.includes("path.includes('/') ? '/' : ''") && search.includes("handle.collected.stderr?.readFrom(0).text.trim()") &&
    rg.includes("stdout.setEncoding('utf8')") && rg.includes('await handle.waitForExit()'), 'process contract');
  need(base.includes('--null') && search.includes("readRipgrepLines(handle, '\\0'") &&
    search.includes("const depth = a.path.split('/').length - b.path.split('/').length") &&
    search.includes('depth || (a.path < b.path ? -1 : 1)'), 'record framing or order');
  const exitTemplate = match(search,/new RemoteError\('workspace-file\/search-failed', `(Workspace file search exited[^`]+?)\$\{stderr.length/);
  const exitPieces = exitTemplate.split(/\$\{outcome\.(?:exitCode|signal)\}/);
  need(exitPieces.length === 3 && exitTemplate.includes('${outcome.exitCode}' + exitPieces[1] + '${outcome.signal}'), 'exit diagnostic');
  const exitChecks = [...search.matchAll(/outcome\.exitCode !== (\d+)/g)].map(m=>m[1]);
  need(exitChecks.length > 0 && search.includes('!stopped && (outcome.signal !== null'), 'exit classification');
  need(subprocess.includes('!SENSITIVE_ENV_PATTERN.test(key)') && subprocess.includes('!key.toUpperCase().startsWith(DSH_ENV_PREFIX)'), 'child environment');
  const scrub = match(subprocess,/SENSITIVE_ENV_PATTERN = \/([A-Z|]+)\/i/).split('|');
  const arr = a=>'&[' + a.map(x=>JSON.stringify(x)).join(', ') + ']';
  const constant = (k,v)=>'pub const ' + k + ': &str = ' + JSON.stringify(v) + ';';
  return ['// Generated from the workspace search endpoint, packaged ripgrep and local child environment.',
    ...limits, 'pub const ARGS: &[&str] = ' + arr([arg,...base]) + ';',
    'pub const VCS: &[&str] = ' + arr(array.map(n=>n.text)) + ';',
    'pub const SCRUB: &[&str] = ' + arr(scrub) + ';', constant('PRIVATE_ENV',match(types,/DSH_ENV_PREFIX = '([^']+)'/)),
    constant('EMPTY_QUERY',match(api,/query.length === 0\) throw new RemoteError\('gateway\/bad-request', '([^']+)'/)),
    constant('NO_PROVIDER',match(api,/subprocess === undefined\) \{\s*throw new RemoteError\('workspace-file\/search-failed', '([^']+)'/)),
    constant('TIMEOUT',match(search,/timeout.abort\(new RemoteError\('workspace-file\/search-failed', '([^']+)'/)),
    constant('LAUNCH_PREFIX',match(search,/search-failed', `([^`$]+)\$\{String\(cause\)/)),
    constant('LAUNCH_SUFFIX',match(search,/\$\{String\(cause\)\}([^`]+)`/)),
    'pub const EXIT_MESSAGE: &[&str; 3] = ' + arr(exitPieces) + ';',
    '#[cfg(windows)]', "pub fn spawn_errno(code: i32) -> (&'static str, bool) { match code {",
    ...errno.map(([,num,label])=> '    ' + num + ' => (' + JSON.stringify(label) + ', ' + detail.includes(label) + '),'),
    '    _ => ("UNKNOWN", false),', '} }',
    'pub const ACCEPTED_EXITS: &[i64] = &[' + exitChecks.join(', ') + '];',''].join('\n');
}
