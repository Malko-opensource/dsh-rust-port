import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { operationHistoryContract, operationHistorySources, operationHistoryTarget } from './operation-history.mjs';

const read = p => readFileSync(new URL('../' + p, import.meta.url),'utf8');

test('desktop history uses locked diagnostic syntax, open-handle rotation, limits and report bytes', () => {
  const sources = new Map(operationHistorySources.map(p=>[p,read('upstream/adapters/'+p)]));
  const lock = read('upstream/browser-dependencies/pnpm-lock.yaml');
  assert.equal(operationHistoryContract(sources,lock),read(operationHistoryTarget));
  const [history,report,diagnostic,,,worker] = operationHistorySources;
  const change = (path,before,after) => {
    const copy = new Map(sources);
    assert.ok(copy.get(path).includes(before));
    copy.set(path,copy.get(path).replace(before,after));
    return operationHistoryContract(copy,lock);
  };
  assert.match(change(history,'WINDOWS_OPEN_RETRY_LIMIT = 4','WINDOWS_OPEN_RETRY_LIMIT = 6'),/RETRY_LIMIT: u64 = 6;/);
  assert.match(change(diagnostic,'string().max(256)','string().max(132)'),/TARGET_UNITS: usize = 132;/);
  assert.match(change(history,'16 * 1024','8 * 1024'),/READ_CHUNK: usize = 8192;/);
  const status = '    queuedBytes: z.number().int().nonnegative(),\n    disabled: z.boolean(),';
  assert.match(change(worker,status,'    disabled: z.boolean(),\n    queuedBytes: z.number().int().nonnegative(),'),
    /"disabled": status.disabled,\s*"queuedBytes": status.queued_bytes/);
  assert.throws(()=>change(history,'handle.stat({ bigint: true })','handle.stat()'),/reader/);
  assert.throws(()=>change(report,'renderHeader(records.length) + completionFooter','renderHeader(0) + completionFooter'),/report/);
  assert.throws(()=>operationHistoryContract(sources,lock.replace(/(\n  zod@[^\n]+\n    resolution: \{integrity: )[^}]+/,'$1bad')),/integrity/);
});
