// Thread-policy ratchet (layer A): the counts in inventory/thread-policy-baseline.json may
// only go down. See tools/thread-policy.mjs.
import assert from 'node:assert/strict';
import test from 'node:test';
import {
  baselineOf, dropTestItems, formatTotals, kinds, nextBaseline, ratchet, readBaseline, scanSource, scanTree, stripRust, totals,
} from './thread-policy.mjs';

const counts = (path, text) => scanSource(path, text).counts;

test('thread policy: comments, strings and test items are not counted', () => {
  const text = [
    '// std::thread::spawn(|| ()) in a comment',
    '/* tokio::task::spawn_blocking( /* nested */ block_on( */',
    'let a = "std::thread::spawn(";',
    'let b = r#"handle.block_on(x)"#;',
    "let c = '\"'; let d = '\\''; fn e<'a>(x: &'a str) {}",
    '#[cfg(test)]',
    'mod tests { fn t() { std::thread::spawn(|| ()); } }',
    '#[test] fn u() { tokio::task::spawn_blocking(|| ()); }',
    '#[cfg(not(test))]',
    'fn live() { std::thread::spawn(|| ()); }',
  ].join('\n');
  const result = scanSource('runtime/src/x.rs', text);
  assert.deepEqual(result.counts, {thread: 1, blocking: 0, runtime: 0, block_on: 0, send_sync: 0, thread_id: 0});
  assert.deepEqual(result.sites, [{kind: 'thread', line: 10}]);
  // Line numbers survive stripping.
  assert.equal(stripRust(text).split('\n').length, text.split('\n').length);
  assert.equal(dropTestItems('#[cfg(test)]\nuse a::b;\nfn f() {}').trim(), 'fn f() {}');
  // A test-only struct field ends at its comma, not at the next item.
  assert.equal(counts('runtime/src/x.rs', 'struct S {\n#[cfg(test)]\n hook: Hook,\n}\nfn f() { std::thread::spawn(g); }').thread, 1);
});

test('thread policy: every kind is recognised', () => {
  const text = [
    'std::thread::spawn(f); thread::Builder::new().name(n).spawn(f); std::thread::scope(|s| ());',
    'tokio::task::spawn_blocking(f); handle.spawn_blocking(f); tokio::task::block_in_place(f);',
    'Runtime::new(); Builder::new_multi_thread(); Builder::new_current_thread();',
    'Handle::current().block_on(f); runtime.block_on(f); tauri::async_runtime::block_on(f);',
    'let owner: Option<ThreadId> = Some(std::thread::current().id());',
    'fn on<L: Fn() + Send + Sync>(l: L) {}',
  ].join('\n');
  assert.deepEqual(counts('runtime/src/plugins/x.rs', text), {thread: 3, blocking: 3, runtime: 3, block_on: 3, send_sync: 0, thread_id: 2});
  assert.equal(counts('runtime/src/plugin_host/events.rs', text).send_sync, 1);
  // The sanctioned doors are counted too (their counts are recorded, not exempt).
  assert.equal(counts('runtime/src/offthread.rs', text).thread, 3);
  // A marker exempts the next match of the kinds it names, once.
  const marked = '// thread-policy: allow(runtime, block_on) main runtime\nlet rt = Builder::new_current_thread();\nrt.block_on(f);\nrt.block_on(g);';
  assert.deepEqual(scanSource('runtime/src/sdk_cli.rs', marked).sites, [{kind: 'block_on', line: 4}]);
});

test('thread policy: the ratchet has no easy way around it', () => {
  const p = 'runtime/src/plugins/x.rs';
  // Spacing, aliases, glob-style imports and re-exports.
  assert.equal(counts(p, 'fn f() { std::thread :: spawn (g); thread::Builder :: new(); }').thread, 2);
  assert.equal(counts(p, 'use std::thread::spawn as t;\nfn f() { t(|| ()); t(|| ()); }').thread, 2);
  assert.equal(counts(p, 'use std::thread::{self, spawn};\nfn f() { spawn(|| ()); }').thread, 1);
  assert.equal(counts(p, 'use std::thread::Builder as B;\nfn f() { B::new().spawn(g); }').thread, 1);
  assert.equal(counts(p, 'pub use std::thread::spawn;').thread, 1);
  assert.equal(counts(p, 'use tokio::task::spawn_blocking as sb;\nasync fn f() { sb(g).await; }').blocking, 1);
  assert.equal(counts(p, 'use tokio::task::spawn_blocking;\nasync fn f() { spawn_blocking(g).await; }').blocking, 1);
  assert.equal(counts(p, 'use tokio::task::spawn;\nfn f() { spawn(g); }').thread, 0, 'tokio::task::spawn is not a thread');
  // Every spawn inside a scope.
  assert.equal(counts(p, 'fn f() { std::thread::scope(|s| { s.spawn(a); s.spawn(b); s.spawn(c); }); }').thread, 3);
  assert.equal(counts(p, 'fn f() { std::thread::scope(|s| { a(s); }); }').thread, 1);
  // Bound order and extra bounds in between.
  const host = 'runtime/src/plugin_host/registries/x.rs';
  assert.equal(counts(host, "trait A: Sync + Send {} type L = dyn Fn() + Send + 'static + Sync; trait B: Send + Sync {}").send_sync, 3);
  // Thread identity through a binding.
  assert.equal(counts(p, 'fn f() { let t = std::thread::current(); let id = t.id(); }').thread_id, 1);
  // Markers in test code or string literals exempt nothing; markers reach 15 lines.
  const spawnLater = 'fn f() { std::thread::spawn(g); }';
  assert.equal(counts(p, `#[cfg(test)]\nmod tests {\n // thread-policy: allow(thread)\n}\n${spawnLater}`).thread, 1);
  assert.equal(counts(p, `const S: &str = "thread-policy: allow(thread)";\n${spawnLater}`).thread, 1);
  assert.equal(counts(p, `// thread-policy: allow(thread)\n${'\n'.repeat(16)}${spawnLater}`).thread, 1);
  assert.equal(counts(p, `// thread-policy: allow(thread)\n${spawnLater}`).thread, 0);
  // Test-only files and cfg(all(.., test)) items are test code.
  assert.equal(counts(p, `#![cfg(test)]\n${spawnLater}`).thread, 0);
  assert.equal(counts(p, `#[cfg(all(unix, test))]\n${spawnLater}\n${spawnLater}`).thread, 1);
});

test('thread policy: the ratchet fails on a rise and passes on a stay or a drop', () => {
  const baseline = {mode: 'report', files: {'runtime/src/a.rs': {thread: 2}, 'runtime/src/b.rs': {block_on: 1}}};
  const scan = files => ({files, totals: totals(files)});
  assert.deepEqual(ratchet(scan({'runtime/src/a.rs': {thread: 2}, 'runtime/src/b.rs': {block_on: 1}}), baseline).rises, []);
  const dropped = ratchet(scan({'runtime/src/a.rs': {thread: 1}}), baseline);
  assert.deepEqual(dropped.rises, []);
  assert.equal(dropped.drops.length, 2);
  assert.deepEqual(ratchet(scan({'runtime/src/a.rs': {thread: 3}, 'runtime/src/b.rs': {block_on: 1}}), baseline).rises,
    [{path: 'runtime/src/a.rs', kind: 'thread', now: 3, allowed: 2}]);
  // A new file starts at zero; moving a site to another file is a rise there.
  assert.deepEqual(ratchet(scan({'runtime/src/a.rs': {thread: 1}, 'runtime/src/c.rs': {thread: 1}}), baseline).rises,
    [{path: 'runtime/src/c.rs', kind: 'thread', now: 1, allowed: 0}]);
  // Deny mode: zero everywhere, whatever the recorded counts, except the sanctioned doors.
  assert.equal(ratchet(scan({'runtime/src/a.rs': {thread: 1}}), {...baseline, mode: 'deny'}).rises.length, 1);
  assert.equal(ratchet(scan({'runtime/src/offthread.rs': {thread: 1}}), {mode: 'deny', files: {'runtime/src/offthread.rs': {thread: 1}}}).rises.length, 0);
  // --write-baseline refuses a rise unless it is accepted by name; it lowers freely.
  const previous = {mode: 'report', files: {'runtime/src/a.rs': {thread: 1}}};
  const raised = scan({'runtime/src/a.rs': {thread: 2}});
  assert.deepEqual(nextBaseline(raised, previous).refused.map(r => `${r.path}:${r.kind}`), ['runtime/src/a.rs:thread']);
  assert.deepEqual(nextBaseline(raised, previous, new Set(['runtime/src/a.rs:thread'])).refused, []);
  const lowered = nextBaseline(scan({}), previous);
  assert.deepEqual([lowered.refused, lowered.baseline.files], [[], {}]);
});

test('thread policy: no file rises above inventory/thread-policy-baseline.json', () => {
  const baseline = readBaseline();
  const scan = scanTree();
  const {rises, drops} = ratchet(scan, baseline);
  console.log(`thread policy (${baseline.mode}): ${formatTotals(scan.totals)}; baseline ${formatTotals(baseline.totals)}`);
  if (drops.length) console.log(`thread policy: ${drops.length} count(s) below baseline; lock them in with node tools/thread-policy.mjs --write-baseline`);
  assert.deepEqual(rises, [], 'a file gained threads, blocking jobs, runtimes, block_on, Send + Sync host bounds or ThreadId checks; route the work through runtime::offthread / runtime::mailbox (integrator/briefs/thread-policy.md)');
  assert.deepEqual(Object.keys(baseline.totals), [...kinds, 'all']);
  assert.deepEqual(baselineOf(scan).totals, scan.totals);
});
