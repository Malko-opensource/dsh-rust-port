import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdir, mkdtemp, link, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';
import ts from 'typescript';
import { Worker } from 'node:worker_threads';

const root = fileURLToPath(new URL('../', import.meta.url));
const runId = 'c254ab28-97c9-4382-95e6-2db9c66f98c8';
const id = 'c254ab28-97c9-4382-95e6-2db9c66f98c9';
const limits = { bytes: 65536, recordBytes: 4096, records: 100, outputBytes: 65536 };
const basic = Buffer.from([0x62,0x61,0x73,0x69,0x63,0,0x0d,0x0a,0xff]);
const footer = '--- operation history collection complete; consult omission counters above ---\n';

// All four modules are compiled in full. Redirect only runtime module specifiers so the
// reference can resolve the pinned package from the verifier's temporary module directory.
async function sourceApi(temp) {
  const files = [
    ['packages/boot/plugin-manager/src/diagnostic.ts','1250e8d5cbbf805754a41947ca9307af886a38b3','diagnostic',[['zod',import.meta.resolve('zod')]]],
    ['apps/desktop/src/operation-history.ts','ef0cc6b370aeb0fde8e0d7dacd2319d9a8db2305','history',[['@deepseek-ai/dsh-plugin-manager/diagnostic','./diagnostic.mjs']]],
    ['apps/desktop/src/operation-report.ts','2c023abf8208b9b46e4227df68ff5a886c47c74d','report',[['./operation-history.ts','./history.mjs']]],
    ['apps/desktop/src/operation-report-worker.ts','c7ee527b77785df5193c127f32eaa2f763bf7801','worker',
      [['zod',import.meta.resolve('zod')],['./operation-report.ts','./report.mjs']]],
  ];
  for (const [path, blob, name, imports] of files) {
    const bytes = await readFile(join(root, 'upstream/adapters', path));
    assert.equal(createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes).digest('hex'), blob, path);
    let { outputText } = ts.transpileModule(bytes.toString('utf8'), {
      compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext },
    });
    for (const [from, to] of imports) {
      const specifier = "from '" + from + "'";
      assert.equal(outputText.split(specifier).length, 2, 'Expected one runtime import of ' + from);
      outputText = outputText.replace(specifier, 'from ' + JSON.stringify(to));
    }
    await writeFile(join(temp, name + '.mjs'), outputText);
  }
  const history = await import(pathToFileURL(join(temp, 'history.mjs')).href);
  const report = await import(pathToFileURL(join(temp, 'report.mjs')).href);
  return { ...history, ...report };
}

function workerAppend(temp, workerData) {
  return new Promise((resolve,reject) => {
    const worker = new Worker(pathToFileURL(join(temp,'worker.mjs')), {workerData});
    let appended = false;
    worker.on('message',value=>{ appended = value === true; });
    worker.once('error',reject);
    worker.once('exit',code=>code === 0 ? resolve(appended) : reject(Error('reference worker exit ' + code)));
  });
}

function record(target, fields = {}) {
  return JSON.stringify({ runId, transportDropped: 0, credential: 'private', operation:
    { id, time: '2026-10-19T00:00:00.000Z', reason: 'plugin', phase: 'started',
      target, stage: 'enable', diagnostic: 'private', ...fields } }) + '\n';
}

async function exclusiveReader(path) {
  const koffi = (await import('koffi')).default;
  const kernel = koffi.load('kernel32.dll');
  const open = kernel.func('__stdcall','CreateFileW','intptr',['str16','uint','uint','void*','uint','uint','intptr']);
  const close = kernel.func('__stdcall','CloseHandle','int',['intptr']);
  const handle = open(path, 0x80000000, 0, null, 3, 0x80, 0);
  assert.notEqual(Number(handle), -1, 'Open exclusive history segment');
  return () => assert.equal(close(handle), 1);
}

async function reportBytes(path, kind) {
  if (kind === 'directory') return null;
  try { return await readFile(path); }
  catch (e) { if (e.code === 'ENOENT') return null; throw e; }
}

test('Windows real pinned history reader and report appender match the Rust collector on the same segments', {
  skip: process.platform !== 'win32',
}, async t => {
  const temp = await mkdtemp(join(tmpdir(), 'dsh-history-differential-'));
  const releases = [];
  t.after(async () => {
    try { for (const release of releases) release(); }
    finally { await rm(temp,{recursive:true,force:true,maxRetries:3}); }
  });
  const reference = await sourceApi(temp);
  const many = Array.from({length:20}, (_,i)=>record('测试插件-' + i)).join('');
  const old = record('older', {phase:'unknown', enabled:false});
  const latest = record('newest', {phase:'settled', version:'🐿', application:'failed',
    changed:false, errorCode:'unsupported-platform', restartReason:'host-module'});
  const journal = {dropped:1, failed:2, queuedBytes:31, disabled:false, repairedSegments:4};
  const names = ['operations.jsonl','operations.previous.jsonl'];
  const rows = [];

  async function add(label, current, previous, options = {}) {
    const directory = join(temp,label);
    await mkdir(directory);
    for (const [i,segment] of [current,previous].entries()) {
      const path = join(directory,names[i]);
      if (segment === undefined) continue;
      if (segment === 'directory') await mkdir(path);
      else if (segment === 'alias') await link(join(directory,names[0]),path);
      else await writeFile(path,segment);
    }
    await writeFile(join(directory,'unowned.jsonl'),record('never'));
    if (options.lock) releases.push(await exclusiveReader(join(directory,names[0])));
    const report = join(directory,'native.report');
    const referenceReport = join(directory,'node.report');
    for (const file of [report,referenceReport]) {
      if (options.report === 'directory') await mkdir(file);
      else if (options.report !== 'absent') await writeFile(file,basic);
    }
    const input = {directory,report,worker:options.worker ?? false,limits:{...limits,...options.limits},cancelled:options.cancelled ?? false,journal:options.journal ?? null};
    const signal = input.cancelled ? AbortSignal.abort() : new AbortController().signal;
    let history = null, error = null;
    try { history = JSON.stringify(await reference.readOperationHistory(directory,input.limits,signal)); }
    catch (failure) { assert.ok(failure instanceof RangeError); error = failure.message; }
    const appended = input.worker ? await workerAppend(temp,{reportPath:referenceReport,directory,limits:input.limits,journal:input.journal})
      : await reference.appendOperationReport(referenceReport,directory,input.limits,signal,input.journal);
    const bytes = await reportBytes(referenceReport,options.report);
    rows.push({label, input, kind:options.report, expected:{history,error,appended}, bytes});
    return rows.at(-1);
  }

  const mixed = await add('mixed',many + '{invalid}\n' + latest + '{"partial"',old,{journal});
  const m = JSON.parse(mixed.expected.history);
  assert.equal(m.records.length,22);
  assert.equal(m.records[0].operation.target,'newest');
  assert.equal(m.records.at(-1).operation.target,'older');
  assert.deepEqual([m.filesRead,m.invalidRecords,m.truncated,m.unavailableFiles],[2,1,true,0]);
  assert.ok(!mixed.bytes.includes('private') && !mixed.bytes.includes('never'));
  const worker = await add('worker-journal-projection', latest, old, {journal,worker:true});
  assert.ok(worker.bytes.includes('{"dropped":1,"failed":2,"repairedSegments":4,"queuedBytes":31,"disabled":false}'));
  const valid = await add('record-budget',many,old,{limits:{records:3}});
  assert.equal(JSON.parse(valid.expected.history).records.length,3);
  const partial = await add('byte-cutoff',old+latest,undefined,{limits:{bytes:Buffer.byteLength(latest)}});
  assert.ok(JSON.parse(partial.expected.history).truncated);
  assert.equal(JSON.parse(partial.expected.history).records.length,0);
  const aliases = await add('rotated-alias',latest,'alias');
  assert.deepEqual([JSON.parse(aliases.expected.history).filesRead, JSON.parse(aliases.expected.history).truncated],[1,true]);
  for (const [label,segment] of [['absent',undefined],['empty',''],['nonempty',old]]) {
    const result = await add('exact-'+label,latest,segment,{limits:{bytes:Buffer.byteLength(latest),records:1}});
    assert.equal(JSON.parse(result.expected.history).truncated,label === 'nonempty');
  }
  const invalid = await add('invalid-and-oversized',' '.repeat(8192)+'\n\n'+record('x',{phase:'settled'}),old);
  assert.equal(JSON.parse(invalid.expected.history).invalidRecords,2);
  for (const [label,current,options] of [['nonregular','directory',{}],['exclusive',latest,{lock:true}]]) {
    const result = await add(label,current,old,options);
    const facts = JSON.parse(result.expected.history);
    assert.deepEqual([facts.filesRead,facts.invalidRecords,facts.unavailableFiles,facts.records[0].operation.target],[1,0,1,'older']);
  }
  const empty = await add('no-segments',undefined,undefined);
  const minimum = empty.bytes.length-basic.length;
  const exact = await add('exact-report-cap',undefined,undefined,{limits:{outputBytes:minimum}});
  assert.ok(exact.expected.appended);
  const refused = await add('one-byte-short',undefined,undefined,{limits:{outputBytes:minimum-1}});
  assert.ok(!refused.expected.appended);
  const omitted = await add('omit-older',many,undefined,{limits:{outputBytes:1050}});
  const summary = JSON.parse(omitted.bytes.subarray(basic.length).toString().split('\n').find(line=>line.startsWith('{')));
  assert.ok(summary.outputRecordsOmitted > 0 && summary.records.length + summary.outputRecordsOmitted === 20);
  await add('escaped-and-malformed-utf8',Buffer.concat([Buffer.from(record('\ud800')),Buffer.from(record('q').replace('"q"','"\ufffd"')).map(b=>b===0xef ? 0xff : b)]),undefined);
  await add('report-create',latest,undefined,{report:'absent'});
  await add('append-failure',latest,undefined,{report:'directory'});
  await add('cancelled',latest,old,{cancelled:true});
  await add('bad-read-budget',latest,old,{limits:{records:0}});
  await add('bad-output-budget',latest,old,{limits:{outputBytes:0.5}});

  const result = spawnSync('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','operation_history_parity'],
    {cwd:root, input:JSON.stringify(rows.map(r=>r.input)), encoding:'utf8', windowsHide:true, maxBuffer:8<<20});
  if (result.error) throw result.error;
  assert.equal(result.status,0,[result.signal,result.stderr,result.stdout].join('\n'));
  const actual = JSON.parse(result.stdout);
  assert.equal(actual.length,rows.length);
  for (const [i,row] of rows.entries()) {
    await t.test(row.label, async () => {
      assert.deepEqual(actual[i],row.expected,'all counters, ordered sanitized records, error and append outcome');
      const bytes = await reportBytes(row.input.report,row.kind);
      assert.deepEqual(bytes,row.bytes,'complete report bytes including binary basic prefix');
      if (bytes !== null) {
        if (row.kind !== 'absent') assert.deepEqual(bytes.subarray(0,basic.length),basic);
        assert.equal(bytes.subarray(-footer.length).toString() === footer, row.expected.appended);
        if (!row.expected.appended) assert.deepEqual(bytes,basic);
      }
    });
  }
});

test('Windows pinned operation journal and Rust writer retain identical diagnostic segments', {
  skip: process.platform !== 'win32',
}, async t => {
  const temp = await mkdtemp(join(tmpdir(), 'dsh-journal-differential-'));
  t.after(() => rm(temp, {recursive:true,force:true,maxRetries:3}));
  const bytes = await readFile(join(root, 'upstream/adapters/apps/desktop/src/operation-journal.ts'));
  assert.equal(createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes).digest('hex'),
    'b72cc6baacea8008d72bcd42488a164d61fab0ed');
  const {outputText} = ts.transpileModule(bytes.toString('utf8'), {
    compilerOptions: {target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext},
  });
  const source = join(temp, 'journal.mjs');
  await writeFile(source, outputText);
  const {OperationJournal} = await import(pathToFileURL(source).href);
  const names = ['operations.jsonl','operations.previous.jsonl'];
  const scenarios = [
    {label:'rotate', segmentBytes:128, initial:Array.from({length:1000},(_,i)=>JSON.stringify({operation:i})), afterDrain:['{"resume":true}']},
    {label:'repair-tail', segmentBytes:64, current:'{"keep":1}\n{"partial":', previous:'{"history":1}\n',
      initial:['{"unicode":"🦀"}','{"line":\r1}','{"tooLong":"'+'x'.repeat(32)+'"}'], afterDrain:['{"resume":true}']},
    {label:'oversize', segmentBytes:64, current:'x'.repeat(1000), previous:'y'.repeat(1000), initial:['{"new":1}'], afterDrain:[]},
    {label:'unwritable', segmentBytes:64, blocked:true, initial:['{"new":1}'], afterDrain:['{"later":1}']},
  ];
  const inputs = [], expected = [];
  async function fixture(path, row) {
    if (row.blocked) {
      await writeFile(path, 'untouched');
      return;
    }
    await mkdir(path);
    await Promise.all([row.current,row.previous].map((value, i) =>
      value === undefined ? undefined : writeFile(join(path,names[i]),value)));
  }
  for (const row of scenarios) {
    const js = join(temp,row.label+'-js'), rust = join(temp,row.label+'-rust');
    await Promise.all([fixture(js,row),fixture(rust,row)]);
    inputs.push({directory:rust,segmentBytes:row.segmentBytes,initial:row.initial,afterDrain:row.afterDrain});
    const journal = new OperationJournal(js,{segmentBytes:row.segmentBytes,recordBytes:32,queuedBytes:32_000});
    const initial = row.initial.map(line => journal.enqueue(line));
    const drained = await journal.drain(5000);
    const resumed = row.afterDrain.map(line => journal.enqueue(line));
    await journal.close();
    const closed = journal.enqueue('{}');
    const segments = row.blocked ? [null,null] : await Promise.all(names.map(async name => {
      const content = await reportBytes(join(js,name));
      return content?.toString('utf8') ?? null;
    }));
    expected.push({initial,drained,resumed,closed,segments,status:journal.status()});
  }
  const result = spawnSync('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','operation_journal'],
    {cwd:root,input:JSON.stringify(inputs),encoding:'utf8',windowsHide:true,maxBuffer:8<<20});
  if (result.error) throw result.error;
  assert.equal(result.status,0,[result.signal,result.stderr,result.stdout].join('\n'));
  const actual = JSON.parse(result.stdout);
  assert.equal(actual.length,scenarios.length);
  for (const [i,row] of scenarios.entries()) assert.deepEqual(actual[i],expected[i],row.label);
});
