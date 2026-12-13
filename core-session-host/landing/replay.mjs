// Farm replay: the shared tools/original-replay.mjs `run`, but the report goes to
// integ/inventory/replay/<name>.json instead of the shared tree.
// Usage: node replay.mjs <exe> <name> [vitest filters...]
import {checksCopy, prepare} from '../../../dsh-rust-port/tools/original-replay.mjs';
import {spawnSync} from 'node:child_process';
import {existsSync, mkdirSync, readFileSync, writeFileSync} from 'node:fs';
import {resolve, dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
const here = dirname(fileURLToPath(import.meta.url));
const [port, name, ...filters] = process.argv.slice(2);
const out = resolve(here, 'inventory/replay'); mkdirSync(out, {recursive: true});
const raw = resolve(out, name + '.vitest.json');
const env = {...process.env, DSH_SNAPSHOT_SKIP_WEB_ADAPTERS: '1', DSH_PORT_EXECUTABLE: resolve(port)};
if (prepare().length) console.error('Applied the launch switch to the checks copy');
const result = spawnSync(resolve(checksCopy, 'node_modules/.bin/vitest'),
  ['run', '--config', 'vitest.snapshot.config.ts', '--reporter=json', '--outputFile=' + raw, ...filters],
  {cwd: checksCopy, env, stdio: ['ignore', 'ignore', 'inherit'], maxBuffer: 1 << 30});
if (!existsSync(raw)) throw Error('vitest wrote no report (exit ' + result.status + ')');
const report = JSON.parse(readFileSync(raw, 'utf8'));
const scenarios = [];
for (const file of report.testResults ?? []) for (const t of file.assertionResults ?? [])
  scenarios.push({suite: file.name.replace(checksCopy + '/', ''), name: t.fullName ?? t.title, status: t.status,
    failure: t.status === 'failed' ? String(t.failureMessages?.[0] ?? '').split('\n')[0].slice(0, 300) : undefined});
const count = s => scenarios.filter(x => x.status === s).length;
const summary = {label: name, port, at: new Date().toISOString(), passed: count('passed'), failed: count('failed'), total: scenarios.length, scenarios};
writeFileSync(resolve(out, name + '.json'), JSON.stringify(summary, null, 1) + '\n');
console.log(`${name}: ${summary.passed}/${summary.total} passed`);
