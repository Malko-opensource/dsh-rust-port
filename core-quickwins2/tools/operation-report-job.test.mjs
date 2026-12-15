import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import {reportJobContract, reportJobSources, reportJobTarget} from './operation-report-job.mjs';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
test('operation report isolation budgets and exit protocol follow the original worker and shell', () => {
  const sources = new Map(reportJobSources.map(path => [path, read('upstream/adapters/' + path)]));
  const [job, worker, main] = reportJobSources;
  assert.equal(reportJobContract(sources), read(reportJobTarget));
  function change(path, from, to) {
    const next = new Map(sources);
    assert.ok(next.get(path).includes(from));
    next.set(path, next.get(path).replace(from, to));
    return next;
  }
  assert.match(reportJobContract(change(main, 'cancellationGraceMs: 100', 'cancellationGraceMs: 75')), /CLEANUP_MS: u64 = 75;/);
  assert.match(reportJobContract(change(job, 'maxOldGenerationSizeMb: 32', 'maxOldGenerationSizeMb: 27')), /OLD_MB: usize = 27;/);
  assert.match(reportJobContract(change(main, "join(app.getPath('userData'), 'plugin-operations')",
    "join(app.getPath('userData'), 'entries')")), /JOURNAL_DIRECTORY: &str = "entries";/);
  assert.throws(() => reportJobContract(change(job, 'code === 0 && !failed && !cancelled', 'code === 0')), /appended/);
  assert.throws(() => reportJobContract(change(job, 'terminationDeadline - performance.now() - cancellationGraceMs',
    'terminationDeadline - performance.now()')), /cancellationGraceMs/);
  assert.throws(() => reportJobContract(change(worker, '}).nullable()', '}).optional()')), /nullable/);
});
