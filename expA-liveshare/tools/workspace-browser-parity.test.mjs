import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {mkdtemp, mkdir, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {dirname, join} from 'node:path';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import {workspaceBrowserReference} from './reference-workspace-browser.mjs';

const root = fileURLToPath(new URL('../', import.meta.url));
const sortedNames = [
  '가-match.txt', '\u1100\u1161-match.txt', '까-match.txt', '나-match.txt', '한글-match.txt',
  'é-match.txt', 'e\u0301-match.txt', 'Aardvark.txt', 'azure.txt', 'Zebra.txt', 'zinc.txt',
  // Distinct NTFS spellings that collate identically except for letter case.
  'Écho-probe.txt', 'e\u0301cho-probe.txt',
  'ä-match.txt', 'ß-match.txt', 'ss-Match.txt', 'Résumé.txt', 'resume-long.txt',
  'p\u{1f4c1}-match.txt', 'p\ue000-match.txt',
];
const excludedPaths = ['skip[me]', 'nested/root-only'];
const budgets = {maxResults: 200, maxEntries: 1000, graceMs: 3000, timeoutMs: 30000, stderrMaxBytes: 65536};
function search(label, query, options, limits) {
  return {label, kind: 'search', request: {query, includeHidden: false, respectGitignore: true, excludedPaths, ...options},
    limits: {...budgets, ...limits}};
}
const cases = [
  {label: 'all root entries', kind: 'list', path: '.', maxEntries: 1000},
  {label: 'locale order', kind: 'list', path: 'collation', maxEntries: 1000},
  {label: 'exact limit', kind: 'list', path: 'collation', maxEntries: sortedNames.length},
  {label: 'listing truncated', kind: 'list', path: 'collation', maxEntries: 5},
  {...search('basename', '  hIt  ', {}, {maxResults:512,maxEntries:100000}), useProfile:true},
  search('hidden', 'hit', {includeHidden: true}),
  search('ignored', 'hit', {includeHidden: true, respectGitignore: false}),
  search('literal exclusions disabled', 'hit', {includeHidden: true, respectGitignore: false, excludedPaths: []}),
  search('path', 'NESTED/HIT'),
  search('unicode path order', 'match'),
  search('no matches', 'nothing-matches-this-name'),
  search('result cap', 'hit', {}, {maxResults: 2}),
  search('scan cap', 'hit', {}, {maxEntries: 2}),
];

function execute(command, args, options) {
  const result = spawnSync(command, args, {encoding: 'utf8', windowsHide: true, cwd: root, ...options});
  if (result.error) throw result.error;
  assert.equal(result.status, 0, [command, ...args, result.signal, result.stderr, result.stdout].join('\n'));
  return result.stdout;
}

async function makeFixture(workspace) {
  const files = {
    '.gitignore': 'ignored-hit.txt\n', 'ignored-hit.txt': 'ignored',
    '.git/config': '[core]\n\trepositoryformatversion = 0\n', '.git/vcs-hit.txt': 'git',
    '.hg/store/hg-hit.txt': 'hg', '.hidden-hit.txt': 'dot', 'attribute-hit.txt': 'win32 hidden',
    'hit-top.txt': '', 'HIT-loose.md': 'one', 'nested/hit-direct.txt': 'two',
    'nested/hit-directory/sample.md': 'an inferred directory', 'nested/deeper/deep-hit.txt': 'deep',
    'nested/root-only/pruned-hit.txt': 'rooted exclusion', 'other/nested/root-only/keep-hit.txt': 'nested',
    'skip[me]/pruned-hit.txt': 'literal', 'nested/skip[me]/another-hit.txt': 'literal',
    'skipm/keep-hit.txt': 'not a glob', 'nested/no-hit-parent/plain.txt': 'path search',
    ...Object.fromEntries(sortedNames.map((name, index) => ['collation/' + name, 'x'.repeat(index)])),
  };
  await mkdir(join(workspace, 'empty-hit-directory'), {recursive: true});
  for (const [name, bytes] of Object.entries(files)) {
    const path = join(workspace, name);
    await mkdir(dirname(path), {recursive: true});
    // Exclusive create catches a volume collapsing distinct collation-equivalent spellings.
    await writeFile(path, bytes, {flag: 'wx'});
  }
  execute(join(process.env.SystemRoot, 'System32', 'attrib.exe'), ['+H', join(workspace, 'attribute-hit.txt')]);
}

function validateCases(result) {
  const entries = result['locale order'].entries.map(entry => entry.name);
  assert.deepEqual(new Set(entries), new Set(sortedNames));
  assert.deepEqual(result['exact limit'], result['locale order']);
  assert.deepEqual(result['listing truncated'], {path: 'collation', entries: result['locale order'].entries.slice(0, 5), truncated: true});
  const paths = label => result[label].matches.map(match => match.path);
  const plain = paths('basename');
  const hidden = paths('hidden');
  const ignored = paths('ignored');
  assert.ok(plain.includes('HIT-loose.md') && !plain.includes('empty-hit-directory'));
  assert.ok(result.basename.matches.some(match => match.path === 'nested/hit-directory' && match.type === 'directory'));
  assert.ok(plain.indexOf('hit-top.txt') < plain.indexOf('nested/deeper/deep-hit.txt'));
  assert.ok(!plain.includes('.hidden-hit.txt') && hidden.includes('.hidden-hit.txt'));
  assert.ok(hidden.includes('attribute-hit.txt'));
  assert.ok(!hidden.includes('ignored-hit.txt') && ignored.includes('ignored-hit.txt'));
  assert.ok(ignored.includes('skipm/keep-hit.txt') && ignored.includes('other/nested/root-only/keep-hit.txt'));
  assert.ok(!ignored.includes('nested/root-only/pruned-hit.txt') && !ignored.includes('nested/skip[me]/another-hit.txt'));
  assert.ok(paths('literal exclusions disabled').includes('nested/skip[me]/another-hit.txt'));
  assert.ok(!paths('literal exclusions disabled').some(name => /^(?:\.git|\.hg)\//u.test(name)));
  assert.ok(paths('path').includes('nested/hit-directory/sample.md') && !paths('path').includes('hit-top.txt'));
  assert.deepEqual(result['no matches'], {matches: [], truncated: false, incomplete: false});
  assert.deepEqual(result['result cap'], {matches: result.basename.matches.slice(0, 2), truncated: true, incomplete: false});
  assert.equal(result['scan cap'].incomplete, true);
  assert.equal(result['scan cap'].truncated, false);
}

test('Windows stored-session directory order and packaged rg search match the pinned Node services', {
  skip: process.platform !== 'win32',
}, async t => {
  const pins = JSON.parse(readFileSync(new URL('./ripgrep-binaries.json', import.meta.url), 'utf8'));
  const pin = pins.windows[process.arch];
  assert.ok(pin, 'No pinned Windows rg.exe for ' + process.arch);
  const executable = join(root, 'node_modules', pin.package, 'bin', 'rg.exe');
  assert.equal(createHash('sha256').update(readFileSync(executable)).digest('hex'), pin.binarySha256);
  const workspace = await mkdtemp(join(tmpdir(), 'dsh-browser-parity-'));
  t.after(() => rm(workspace, {recursive: true, force: true, maxRetries: 3}));
  await makeFixture(workspace);
  const reference = workspaceBrowserReference(workspace, executable);
  const expected = [];
  for (const item of cases) expected.push(await reference(item));
  validateCases(Object.fromEntries(cases.map(({label}, i) => [label, expected[i]])));
  const probeCases = cases.map(({kind, label, ...args}) => ({[kind]: args}));
  const observed = JSON.parse(execute('cargo', [
    'run', '--quiet', '--locked', '--manifest-path', 'runtime/Cargo.toml', '--example', 'workspace_browser_parity',
  ], {input: JSON.stringify({workspace, executable, cases: probeCases})}));
  assert.equal(observed.length, expected.length);
  for (const [i, item] of cases.entries()) {
    await t.test(item.label, () => assert.deepEqual(observed[i], expected[i],
      item.label + ' (Node ' + process.version + ', ICU ' + process.versions.icu + ', ' + Intl.Collator().resolvedOptions().locale + ')'));
  }
});
