import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { regexes } from 'zod/v4/core';
import ts from 'typescript';

export const operationHistorySources = [
  'apps/desktop/src/operation-history.ts',
  'apps/desktop/src/operation-report.ts',
  'packages/boot/plugin-manager/src/diagnostic.ts',
  'apps/desktop/src/operation-journal.ts',
  'apps/desktop/tests/expected/operation-history.txt',
  'apps/desktop/src/operation-report-worker.ts',
];
export const operationHistoryTarget = 'runtime/src/operation_history/contract.rs';

export function operationHistoryContract(sources, upstreamLock) {
  const [history, report, diagnostic, journal, snapshot, worker] = operationHistorySources.map(path => sources.get(path).toString());
  const need = (ok, name) => { if (!ok) throw Error('Unsupported operation history ' + name); };
  const match = (src, re) => { const m = re.exec(src); need(m, re.source); return m[1]; };
  const literal = (src, re) => ts.createSourceFile('s.ts', 'const s = ' + match(src, re), ts.ScriptTarget.Latest)
    .statements[0].declarationList.declarations[0].initializer.text;
  const string = (name, value) => 'pub(super) const ' + name + ': &str = ' + JSON.stringify(value) + ';';
  const number = (name, value, type='usize') => 'pub(super) const ' + name + ': ' + type + ' = ' + value + ';';
  const list = (name, values) => 'pub(super) const ' + name + ': &[&str] = &[' + values.map(v => JSON.stringify(v)).join(', ') + '];';
  const quoted = value => Array.from(value.matchAll(/'([^']+)'/g), m => m[1]);
  const projectLock = JSON.parse(readFileSync(new URL('../package-lock.json', import.meta.url))).packages['node_modules/zod'];
  const installed = createRequire(import.meta.url)('zod/package.json');
  need(installed.version === projectLock.version && upstreamLock?.includes('\n  zod@' + installed.version
    + ':\n    resolution: {integrity: ' + projectLock.integrity + '}\n'), 'Zod lock integrity');
  const segments = quoted(match(history, /for \(const name of \[([^\]]+)\]\)/));
  const errors = quoted(match(history, /WINDOWS_TRANSIENT_OPEN_ERRORS:[^\n]+?new Set\(\[([^\]]+)\]/));
  need(segments.length === 2 && errors.length > 0, 'segments or transient errors');
  for (const guard of [
    "open(filename, 'r')", 'await handle.stat({ bigint: true })', 'String(info.dev)', 'String(info.ino)',
    'lastReadIdentity !== undefined && identity === lastReadIdentity', 'size > 0 && (bytesRead >= limits.bytes || records.length >= limits.records)',
    'Math.min(size, limits.bytes - bytesRead)', 'if (aborted()) throw error', 'if (readOffset > 0)',
    'buffer.lastIndexOf(10, readOffset - 1)', 'previousLineEnd < 0 && readStart > 0', 'recordBytes > limits.recordBytes',
    "if ((error as NodeJS.ErrnoException).code !== 'ENOENT') unavailableFiles++",
    'return { records, bytesRead, filesRead, truncated, invalidRecords, unavailableFiles, cancelled: cancelled() }',
  ]) need(history.includes(guard), 'reader ' + guard);
  for (const guard of ["JSON.stringify({ journal, ...facts, outputRecordsOmitted: omitted }).slice(0, -1)",
    'renderHeader(records.length) + completionFooter', 'outputBytes + additionalBytes > limits.outputBytes',
    'renderHeader(records.length - encodedRecords.length)', "await writeFile(reportPath, reportSection, { flag: 'a', signal })"])
    need(report.includes(guard), 'report ' + guard);
  const enums = {};
  for (const [, name, fields] of diagnostic.matchAll(/(\w+): z\.enum\(\{([^}]+)\} satisfies/g)) {
    enums[name] = [...fields.matchAll(/'([^']+)': '([^']+)'/g)].map(([,key,value]) => {
      need(key === value, 'enum'); return value;
    });
    need(enums[name].length > 0, 'empty enum');
  }
  const phases = [...diagnostic.matchAll(/phase: z\.literal\('([^']+)'\)/g)].map(m=>m[1]);
  need(phases.join(',') === 'started,unknown,settled' && diagnostic.includes('operation:') &&
    diagnostic.includes("z.discriminatedUnion('phase'") && diagnostic.includes('transportDropped: z.number().int().min(0).max(Number.MAX_SAFE_INTEGER)') &&
    diagnostic.includes('time: z.iso.datetime()') && diagnostic.includes('enabled: z.boolean().optional()') &&
    (diagnostic.match(/z\.uuid\(\)/g) ?? []).length === 2 && diagnostic.includes('changed: z.boolean()') &&
    diagnostic.includes('record.safeParse(value)'), 'whitelist');
  // Object insertion order is observable in JSON.stringify and in the encoded byte budget.
  const keys = (src, scope) => Array.from(match(src,scope).matchAll(/^\s*(\w+):/gm), m=>m[1]).join(',');
  need(keys(diagnostic,/const fields = \{([\s\S]+?)\n\}/) === 'id,time,reason,target,stage,enabled,version' &&
    diagnostic.includes('  runId: z.uuid().transform(value => value as PluginOperationRunId),\n  operation,\n  transportDropped:') &&
    keys(journal,/status\(\): OperationJournalStatus \{\s*return \{([\s\S]+?)\n    \}/) === 'dropped,failed,queuedBytes,disabled,repairedSegments', 'field order');
  need(Object.keys(enums).join(',') === 'reason,stage,application,errorCode,restartReason', 'enum projection');
  const journalSchema = match(worker,/journal: z\.object\(\{([\s\S]*?)\}\)\.nullable\(\)/);
  const workerKeys = [...journalSchema.matchAll(/^\s*(\w+): (z\.[^,]+),/gm)].map(([,key,type]) => {
    need(type === (key === 'disabled' ? 'z.boolean()' : 'z.number().int().nonnegative()'), 'worker journal field');
    return key;
  });
  need([...workerKeys].sort().join(',') === 'disabled,dropped,failed,queuedBytes,repairedSegments' &&
    worker.includes('cancellation.signal, input.journal)'), 'worker journal projection');
  const header = literal(report, /renderHeader = [^\n]+?=> ('[^']+')/);
  const records = literal(report, /\.slice\(0, -1\) \+ ('[^']+')/);
  const footer = literal(report, /const completionFooter = ('[^']+')/);
  need(snapshot.startsWith(header) && snapshot.endsWith(footer), 'pinned report snapshot');
  const scale = /Math\.min\((\d+) \* (\d+), readLength - readOffset\)/.exec(history);
  need(scale, 'read chunk');
  return [
    '// Generated from the Desktop history reader, report appender, diagnostic schema and locked Zod regexes.',
    list('SEGMENTS',segments), '#[cfg(windows)]', list('TRANSIENT_ERRORS',errors),
    ...['INITIAL_MS','MAX_MS','LIMIT'].map(k=>number('RETRY_' + k,match(history,new RegExp('WINDOWS_OPEN_RETRY_' + k + ' = (\\d+)')), 'u64')),
    number('READ_CHUNK',Number(scale[1])*Number(scale[2])),
    string('INVALID_LIMITS',literal(history,/new RangeError\(('.*?')\)/)),
    string('HEADER',header), string('RECORDS',records), string('FOOTER',footer),
    number('TARGET_UNITS',match(diagnostic,/target: z\.string\(\)\.max\((\d+)\)\.nullable\(\)/)),
    number('VERSION_UNITS',match(diagnostic,/version: z\.string\(\)\.max\((\d+)\)\.optional\(\)/)),
    ...Object.entries(enums).map(([k,v])=>list(k.replace(/[A-Z]/g,x=>'_'+x).toUpperCase(),v)),
    list('PHASE',phases), string('UUID',regexes.uuid().source),
    string('DATETIME',regexes.datetime({}).source.replaceAll('\\d', '[0-9]')),
    'pub(super) fn worker_journal(status: &super::JournalStatus) -> serde_json::Value {',
    '    serde_json::json!({',
    ...workerKeys.map(key=>'        ' + JSON.stringify(key) + ': status.' + key.replace(/[A-Z]/g,x=>'_'+x.toLowerCase()) + ','),
    '    })', '}', '#[cfg(test)]', string('EXPECTED_REPORT',snapshot), '',
  ].join('\n');
}
