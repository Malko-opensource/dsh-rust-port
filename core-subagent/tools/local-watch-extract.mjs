// Reproduce the checked-in watch policy from the archive identified by the
// pinned dependency lock. Never load or execute JavaScript from the archive.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';

const archive = resolve(process.argv[2]);
const lock = readFileSync(process.argv[3], 'utf8');
const version = '5.0.0';
const integrity = /\n  chokidar@5\.0\.0:\n    resolution: \{integrity: (sha512-[^}]+)\}/.exec(lock)?.[1];
if (integrity !== 'sha512-' + createHash('sha512').update(readFileSync(archive)).digest('base64')) throw Error('Chokidar archive does not match the pinned lock');
const read = name => execFileSync('tar', ['-xOf', archive, 'package/' + name], { encoding: 'utf8' });
if (JSON.parse(read('package.json')).version !== version) throw Error('Chokidar version');
const index = read('index.js'), handler = read('handler.js');
const match = (s, regex) => { const m = regex.exec(s); if (!m) throw Error('Chokidar policy changed: ' + regex.source); return m[1]; };
const binaryExtensions = [...match(handler, /const binaryExtensions = new Set\(\[([\s\S]+?)\]\);/).matchAll(/'([^']+)'/g)].map(m => m[1]);
if (!handler.includes('enableBin && isBinaryPath(basename) ? opts.binaryInterval : opts.interval') ||
    !handler.includes('curr.size !== prev.size || currmtime > prev.mtimeMs || currmtime === 0') ||
    !index.includes('opts.interval = Number.parseInt(envInterval, 10)') ||
    !index.includes("envLower === 'false' || envLower === '0'") || !index.includes('opts.usePolling = !!envLower;'))
  throw Error('Chokidar poll policy changed');
process.stdout.write(JSON.stringify({ version, integrity,
  usePolling: match(index, /const envPoll = process\.env\.(\w+);/),
  intervalEnv: match(index, /const envInterval = process\.env\.(\w+);/),
  interval: Number(match(index, /\n\s+interval: (\d+),/)), binaryInterval: Number(match(index, /\bbinaryInterval: (\d+),/)),
  binaryExtensions }, null, 2) + '\n');
