// Thread-policy ratchet (integrator/briefs/thread-policy.md, layer A).
//
// Counts, per Rust source file of runtime/src and desktop/src, the code that lets
// host state leave the runtime thread:
//   thread     std::thread::spawn / thread::Builder::new / thread::scope
//   blocking   spawn_blocking / block_in_place
//   runtime    Runtime::new / new_multi_thread / new_current_thread (extra runtimes)
//   block_on   block_on( (Handle::block_on, nested runtimes, tauri::async_runtime)
//   send_sync  `Send + Sync` bounds in runtime/src/plugin_host (listener and service
//              bounds that let other threads hold host callbacks; layer C drops them)
//   thread_id  ThreadId / thread::current().id() reentrancy checks
// Test code (#[cfg(test)] / #[test] items, tests.rs, *_tests.rs, tests/ dirs),
// comments and string literals are not counted. The sanctioned modules
// (runtime/src/offthread.rs, mailbox.rs, host_thread.rs) are not counted.
// A comment `thread-policy: allow(kind, ...) reason` exempts the next match of each
// named kind after it (used once, for the main runtime in sdk_cli.rs).
//
// inventory/thread-policy-baseline.json holds the counts of the tree it was written
// from. tools/thread-policy.test.mjs fails when a file's count of a kind rises above
// it (ratchet; drops pass). Report mode now ("mode": "report"). When every total is
// zero, set "mode": "deny" in the baseline: the test then requires zero everywhere,
// and the clippy lint goes to deny (Cargo.toml `[lints.clippy] disallowed_methods =
// "deny"`).
//
// CLI: node tools/thread-policy.mjs            totals and the files above baseline
//      node tools/thread-policy.mjs --sites [kind]   every counted site
//      node tools/thread-policy.mjs --write-baseline (re)write the baseline
import {readdirSync, readFileSync, writeFileSync, statSync} from 'node:fs';
import {join, relative, sep} from 'node:path';
import {fileURLToPath} from 'node:url';

export const kinds = ['thread', 'blocking', 'runtime', 'block_on', 'send_sync', 'thread_id'];
export const roots = ['runtime/src', 'desktop/src'];
export const sanctioned = ['runtime/src/offthread.rs', 'runtime/src/mailbox.rs', 'runtime/src/host_thread.rs'];
export const baselinePath = 'inventory/thread-policy-baseline.json';
const repo = fileURLToPath(new URL('..', import.meta.url));

const patterns = {
  thread: /\bthread::(?:spawn\s*\(|Builder::new\s*\(|scope\s*\()/g,
  blocking: /\b(?:spawn_blocking|block_in_place)\s*(?:::<[^>]*>\s*)?\(/g,
  runtime: /\b(?:Runtime::new\s*\(|new_multi_thread\s*\(|new_current_thread\s*\()/g,
  block_on: /\bblock_on\s*\(/g,
  send_sync: /\bSend\s*\+\s*Sync\b/g,
  thread_id: /\bThreadId\b|\bthread::current\s*\(\s*\)\s*\.\s*id\s*\(/g,
};
const prefilter = /spawn|Builder::new|thread::scope|block_on|block_in_place|Runtime::new|new_multi_thread|new_current_thread|Send\s*\+\s*Sync|ThreadId|current\(\)\s*\.\s*id/;

const blank = text => text.replace(/[^\n]/g, ' ');

/** Replace comments and the contents of string and char literals with spaces (newlines kept). */
export function stripRust(text) {
  let out = '';
  let i = 0;
  const n = text.length;
  while (i < n) {
    const c = text[i];
    const next = text[i + 1];
    if (c === '/' && next === '/') {
      let j = text.indexOf('\n', i);
      if (j < 0) j = n;
      out += blank(text.slice(i, j));
      i = j;
    } else if (c === '/' && next === '*') {
      let depth = 1;
      let j = i + 2;
      while (j < n && depth > 0) {
        if (text[j] === '/' && text[j + 1] === '*') { depth++; j += 2; }
        else if (text[j] === '*' && text[j + 1] === '/') { depth--; j += 2; }
        else j++;
      }
      out += blank(text.slice(i, j));
      i = j;
    } else if ((c === 'r' || (c === 'b' && next === 'r')) && /^(?:b?r)(#*)"/.test(text.slice(i, i + 260)) && !/[A-Za-z0-9_]/.test(text[i - 1] ?? '')) {
      const [, hashes] = /^(?:b?r)(#*)"/.exec(text.slice(i, i + 260));
      const open = text.indexOf('"', i) + 1;
      const close = text.indexOf('"' + hashes, open);
      const end = close < 0 ? n : close + 1 + hashes.length;
      out += text.slice(i, open) + blank(text.slice(open, end - 1 - hashes.length)) + text.slice(end - 1 - hashes.length, end);
      i = end;
    } else if (c === '"') {
      let j = i + 1;
      while (j < n && text[j] !== '"') j += text[j] === '\\' ? 2 : 1;
      out += '"' + blank(text.slice(i + 1, j)) + '"';
      i = j + 1;
    } else if (c === '\'') {
      // A char literal ('x', '\n', '\u{..}') or a lifetime / label ('a).
      let j = -1;
      if (next === '\\') {
        j = text.indexOf('\'', i + 3);
        if (j < 0 || j - i > 12) j = -1;
      } else if (text[i + 2] === '\'' && next !== undefined) j = i + 2;
      else if (text.codePointAt(i + 1) > 0xffff && text[i + 3] === '\'') j = i + 3;
      if (j < 0) { out += c; i++; }
      else { out += '\'' + blank(text.slice(i + 1, j)) + '\''; i = j + 1; }
    } else {
      out += c;
      i++;
    }
  }
  return out;
}

const testAttribute = /#\s*\[\s*(?:cfg\s*\(\s*(?:test\s*\)|(?:all|any)\s*\(\s*test\b[^\]]*\))|test\s*|tokio::test\b[^\]]*)\]/g;

/** Blank every item marked #[cfg(test)], #[test] or #[tokio::test] in stripped text. */
export function dropTestItems(code) {
  const ranges = [];
  let covered = 0;
  const n = code.length;
  for (const match of code.matchAll(testAttribute)) {
    const start = match.index;
    if (start < covered) continue; // inside an item already dropped
    let j = start + match[0].length;
    // Skip whitespace and further attributes.
    for (;;) {
      while (j < n && /\s/.test(code[j])) j++;
      if (code[j] === '#' && /^#\s*\[/.test(code.slice(j, j + 4))) {
        let depth = 0;
        for (; j < n; j++) {
          if (code[j] === '[') depth++;
          else if (code[j] === ']' && --depth === 0) { j++; break; }
        }
      } else break;
    }
    // The item ends at the first `;` outside brackets, or at the brace closing its body;
    // a field, argument or match arm also at a `,` or at the enclosing `}`.
    const item = /^(?:pub\s*(?:\([^)]*\))?\s*)?(?:(?:async|unsafe|const|extern)\s+(?:"\s*"\s+)?)*(?:fn|mod|impl|struct|enum|trait|use|const|static|type|macro_rules!)/.test(code.slice(j, j + 200));
    let depth = 0;
    let end = n;
    for (; j < n; j++) {
      const ch = code[j];
      if (ch === '(' || ch === '[') depth++;
      else if (ch === ')' || ch === ']') depth--;
      else if ((ch === ';' || (ch === ',' && !item)) && depth === 0) { end = j + 1; break; }
      else if (ch === '}' && depth === 0) { end = j; break; }
      else if (ch === '{' && depth === 0) {
        let braces = 0;
        for (; j < n; j++) {
          if (code[j] === '{') braces++;
          else if (code[j] === '}' && --braces === 0) break;
        }
        end = Math.min(j + 1, n);
        break;
      }
    }
    ranges.push([start, end]);
    covered = end;
  }
  if (!ranges.length) return code;
  let out = '';
  let at = 0;
  for (const [start, end] of ranges) {
    out += code.slice(at, start) + blank(code.slice(start, end));
    at = end;
  }
  return out + code.slice(at);
}

const markerPattern = /thread-policy:\s*allow\(([^)]*)\)/g;

/** Count the sites of each kind in one file's text; `path` is repo-relative with '/'. */
export function scanSource(path, text) {
  const counts = Object.fromEntries(kinds.map(kind => [kind, 0]));
  const sites = [];
  if (!prefilter.test(text)) return {counts, sites};
  const lineStarts = [0];
  for (let i = 0; i < text.length; i++) if (text[i] === '\n') lineStarts.push(i + 1);
  const lineOf = offset => {
    let lo = 0, hi = lineStarts.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (lineStarts[mid] <= offset) lo = mid; else hi = mid - 1;
    }
    return lo + 1;
  };
  const markers = [...text.matchAll(markerPattern)].map(m => ({
    offset: m.index,
    kinds: new Set(m[1].split(',').map(s => s.trim()).filter(Boolean)),
  }));
  const code = dropTestItems(stripRust(text));
  const isSanctioned = sanctioned.includes(path);
  const active = kinds.filter(kind => kind === 'send_sync' ? path.startsWith('runtime/src/plugin_host/') : !isSanctioned);
  for (const kind of active) {
    const pending = markers.filter(m => m.kinds.has(kind)).map(m => m.offset);
    for (const match of code.matchAll(patterns[kind])) {
      const marker = pending.findIndex(offset => offset < match.index);
      if (marker >= 0) { pending.splice(marker, 1); continue; }
      counts[kind]++;
      sites.push({kind, line: lineOf(match.index)});
    }
  }
  return {counts, sites};
}

const isTestPath = path => /(^|\/)tests?\.rs$|_tests?\.rs$|(^|\/)tests\//.test(path);

function* rustFiles(dir) {
  for (const entry of readdirSync(dir, {withFileTypes: true})) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) yield* rustFiles(full);
    else if (entry.isFile() && entry.name.endsWith('.rs')) yield full;
    else if (entry.isSymbolicLink()) {
      const stat = statSync(full, {throwIfNoEntry: false});
      if (stat?.isDirectory()) yield* rustFiles(full);
      else if (stat?.isFile() && entry.name.endsWith('.rs')) yield full;
    }
  }
}

/** Scan the tree under `root` (default: this repository). */
export function scanTree(root = repo) {
  const files = {};
  const sites = [];
  for (const base of roots) {
    let dir;
    try { dir = statSync(join(root, base)); } catch { continue; }
    if (!dir.isDirectory()) continue;
    for (const full of rustFiles(join(root, base))) {
      const path = relative(root, full).split(sep).join('/');
      if (isTestPath(path)) continue;
      const result = scanSource(path, readFileSync(full, 'utf8'));
      const nonzero = Object.fromEntries(Object.entries(result.counts).filter(([, count]) => count > 0));
      if (Object.keys(nonzero).length) files[path] = nonzero;
      for (const site of result.sites) sites.push({path, ...site});
    }
  }
  const sorted = Object.fromEntries(Object.keys(files).sort().map(path => [path, files[path]]));
  return {files: sorted, totals: totals(sorted), sites};
}

export function totals(files) {
  const sum = Object.fromEntries(kinds.map(kind => [kind, 0]));
  for (const counts of Object.values(files)) for (const kind of kinds) sum[kind] += counts[kind] ?? 0;
  sum.all = kinds.reduce((acc, kind) => acc + sum[kind], 0);
  return sum;
}

/** Compare a scan with a baseline: rises fail the ratchet, drops may lower the baseline. */
export function ratchet(current, baseline) {
  const rises = [];
  const drops = [];
  const paths = new Set([...Object.keys(current.files), ...Object.keys(baseline.files)]);
  for (const path of [...paths].sort()) {
    for (const kind of kinds) {
      const now = current.files[path]?.[kind] ?? 0;
      const allowed = baseline.mode === 'deny' ? 0 : baseline.files[path]?.[kind] ?? 0;
      if (now > allowed) rises.push({path, kind, now, allowed});
      else if (now < (baseline.files[path]?.[kind] ?? 0)) drops.push({path, kind, now, baseline: baseline.files[path][kind]});
    }
  }
  return {rises, drops};
}

export function baselineOf(scan, mode = 'report') {
  return {
    policy: 'integrator/briefs/thread-policy.md: host state only on the runtime thread; this file is the layer-A ratchet',
    tool: 'tools/thread-policy.mjs (--write-baseline rewrites it; tools/thread-policy.test.mjs enforces it)',
    mode,
    kinds: {
      thread: 'std::thread::spawn / thread::Builder::new / thread::scope outside offthread.rs',
      blocking: 'spawn_blocking / block_in_place outside offthread.rs',
      runtime: 'extra tokio runtimes (Runtime::new, new_multi_thread, new_current_thread)',
      block_on: 'block_on( outside the main runtime',
      send_sync: 'Send + Sync bounds in runtime/src/plugin_host (layer C removes them)',
      thread_id: 'ThreadId reentrancy checks (switch to host_thread::Holder)',
    },
    totals: scan.totals,
    files: scan.files,
  };
}

export function readBaseline(root = repo) {
  return JSON.parse(readFileSync(join(root, baselinePath), 'utf8'));
}

export function formatTotals(sum) {
  return kinds.map(kind => `${kind} ${sum[kind]}`).join(', ') + ` (all ${sum.all})`;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const args = process.argv.slice(2);
  const scan = scanTree();
  if (args[0] === '--write-baseline') {
    writeFileSync(join(repo, baselinePath), JSON.stringify(baselineOf(scan), null, 2) + '\n');
    console.log(`wrote ${baselinePath}: ${formatTotals(scan.totals)}`);
  } else if (args[0] === '--sites') {
    for (const site of scan.sites.filter(site => !args[1] || site.kind === args[1])) console.log(`${site.path}:${site.line}\t${site.kind}`);
  } else {
    const baseline = readBaseline();
    const {rises, drops} = ratchet(scan, baseline);
    console.log(`thread policy (${baseline.mode}): ${formatTotals(scan.totals)}; baseline ${formatTotals(baseline.totals)}`);
    for (const rise of rises) console.log(`ABOVE BASELINE ${rise.path}: ${rise.kind} ${rise.now} > ${rise.allowed}`);
    if (drops.length) console.log(`${drops.length} count(s) below baseline: run --write-baseline to lock them in`);
    process.exitCode = rises.length ? 1 : 0;
  }
}
