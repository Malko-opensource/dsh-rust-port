import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {operationJournalSources,operationJournalContract,operationJournalTarget} from './operation-journal.mjs';

const root = new URL('../', import.meta.url);
const [writer, owner] = operationJournalSources;
const sources = new Map(operationJournalSources.map(path => [
  path, readFileSync(new URL('upstream/adapters/' + path, root),'utf8'),
]));
test('regenerates journal budgets from the pinned writer and shares a deadline across desktop exits', () => {
  const generated = operationJournalContract(sources);
  assert.equal(generated,readFileSync(new URL(operationJournalTarget,root),'utf8'));
  const change = (path, from, to) => {
    assert.ok(sources.get(path).includes(from));
    return new Map(sources).set(path,sources.get(path).replace(from,to));
  };
  assert.match(operationJournalContract(change(owner,'256 * 1024','512 * 1024')),/SEGMENT_BYTES: usize = 524288/);
  assert.throws(() => operationJournalContract(change(owner,'operationJournal?.drain(500)','operationJournal?.drain(250)')),
    /drain calls/);
  assert.throws(() => operationJournalContract(change(writer,'this.failed += this.queue.length','this.failed++')),
    /writeQueue/);
});
