// Replays the pinned original's recorded-session suites (snapshots/sdk, snapshots/acp,
// apps/cli/tests/profiles/*) against either the original `dsh` or a port build.
//
// The suites stay the original's: only the two launch chokepoints of the checks copy
// (resolveExampleLaunch for headless/ACP, resolveDshLaunch for SDK) gain a switch that
// runs DSH_PORT_EXECUTABLE with the same profile arguments instead of Node + bin.ts.
//
// Usage:
//   node tools/original-replay.mjs prepare            apply the launch switch to the checks copy
//   node tools/original-replay.mjs run [--port <exe>] [--name <label>] [vitest filters...]
// Without --port the original runs (baseline). Reports go to inventory/replay/<label>.json.
import {ORIGINAL_ROOT} from './sibling-repos.mjs';
import {spawnSync} from 'node:child_process';
import {existsSync, mkdirSync, readFileSync, writeFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {root} from './convert.mjs';

export const checksCopy = process.env.DSH_ORIGINAL_COPY ?? ORIGINAL_ROOT;
const marker = '// dsh-rust-port: DSH_PORT_EXECUTABLE switch';
const edits = [
  {
    file: 'packages/test-support/loader-smoke/src/index.ts',
    anchor: "  const env: NodeJS.ProcessEnv = { ...clearedProxyEnv(), ...options.env }\n",
    insert: `${marker}\n  if (process.env.DSH_PORT_EXECUTABLE) return { command: process.env.DSH_PORT_EXECUTABLE, args: [...configArgs], env }\n`,
  },
  {
    file: 'packages/sdk/client/src/client.ts',
    anchor: '    this.runtime = runtime ?? resolveDshLaunch(options)\n',
    insert: `    ${marker}\n    if (runtime === undefined && process.env.DSH_PORT_EXECUTABLE) {\n      const args = this.runtime.args\n      const profile = args.indexOf('--profile')\n      const scenarioPatches = (options.patches ?? []).flatMap(path => ['--patch', resolve(process.cwd(), path)])\n      this.runtime = { ...this.runtime, command: process.env.DSH_PORT_EXECUTABLE, args: [...args.slice(profile, profile + 2), ...scenarioPatches] }\n    }\n`,
  },
];

export function prepare(copy = checksCopy) {
  if (!existsSync(resolve(copy, 'node_modules'))) throw Error('The checks copy has no installed dependencies: ' + copy);
  const changed = [];
  for (const {file, anchor, insert} of edits) {
    const path = resolve(copy, file);
    const text = readFileSync(path, 'utf8');
    if (text.includes(marker)) continue;
    if (text.split(anchor).length !== 2) throw Error('Launch chokepoint changed in ' + file);
    let next = text.replace(anchor, anchor + insert);
    if (file.endsWith('client.ts') && !/import \{[^}]*\bresolve\b[^}]*\} from 'node:path'/.test(next)) {
      next = "import { resolve } from 'node:path'\n" + next;
    }
    writeFileSync(path, next);
    changed.push(file);
  }
  return changed;
}

function summarize(report) {
  const scenarios = [];
  for (const file of report.testResults ?? []) {
    for (const test of file.assertionResults ?? []) {
      scenarios.push({suite: file.name.replace(checksCopy + '/', ''), name: test.fullName ?? test.title,
        status: test.status, failure: test.status === 'failed' ? String(test.failureMessages?.[0] ?? '').split('\n')[0].slice(0, 300) : undefined});
    }
  }
  const count = status => scenarios.filter(s => s.status === status).length;
  return {passed: count('passed'), failed: count('failed'), skipped: scenarios.length - count('passed') - count('failed'), total: scenarios.length, scenarios};
}

export function run({port, name, filters = []}) {
  const label = name ?? (port ? 'port' : 'original');
  const out = resolve(root, 'inventory/replay');
  mkdirSync(out, {recursive: true});
  const raw = resolve(out, label + '.vitest.json');
  const env = {...process.env, DSH_SNAPSHOT_SKIP_WEB_ADAPTERS: '1'};
  if (port) {
    if (!existsSync(port)) throw Error('Missing port executable ' + port);
    env.DSH_PORT_EXECUTABLE = resolve(port);
    if (prepare().length) console.error('Applied the launch switch to the checks copy');
  } else delete env.DSH_PORT_EXECUTABLE;
  const result = spawnSync(resolve(checksCopy, 'node_modules/.bin/vitest'),
    ['run', '--config', 'vitest.snapshot.config.ts', '--reporter=json', '--outputFile=' + raw, ...filters],
    {cwd: checksCopy, env, stdio: ['ignore', 'ignore', 'inherit'], maxBuffer: 1 << 30});
  if (!existsSync(raw)) throw Error('vitest wrote no report (exit ' + result.status + ')');
  const summary = {label, port: port ?? null, at: new Date().toISOString(), ...summarize(JSON.parse(readFileSync(raw, 'utf8')))};
  writeFileSync(resolve(out, label + '.json'), JSON.stringify(summary, null, 1) + '\n');
  return summary;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [command, ...rest] = process.argv.slice(2);
  if (command === 'prepare') console.log(JSON.stringify({changed: prepare()}));
  else if (command === 'run') {
    const options = {filters: []};
    for (let i = 0; i < rest.length; i++) {
      if (rest[i] === '--port') options.port = rest[++i];
      else if (rest[i] === '--name') options.name = rest[++i];
      else options.filters.push(rest[i]);
    }
    const {scenarios, ...summary} = run(options);
    console.log(JSON.stringify(summary, null, 2));
  } else throw Error('usage: node tools/original-replay.mjs prepare | run [--port <exe>] [--name <label>] [filters...]');
}
