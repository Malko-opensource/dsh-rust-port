import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const vacuumSource='packages/session/session-persistence-sqlite/src/vacuum.ts';
export const vacuumStore='packages/session/session-persistence-sqlite/src/sqlite.ts';
export const vacuumTarget='runtime/src/sqlite_sessions/compaction_contract.rs';

export function sqliteCompaction(sources) {
  const parse=path=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const vacuum=parse(vacuumSource),store=parse(vacuumStore);
  if(vacuum.parseDiagnostics.length||store.parseDiagnostics.length)throw Error('Invalid SQLite compaction inputs');
  const bodies=new Map(vacuum.statements.filter(ts.isFunctionDeclaration).map(fn=>[fn.name?.text,fn.body?.getText().replace(/\s+/gu,' ')]));
  const methods=new Map(store.statements.filter(ts.isClassDeclaration).flatMap(cls=>cls.members.filter(ts.isMethodDeclaration))
    .map(fn=>[fn.name.getText(),fn.body?.getText().replace(/\s+/gu,' ')]));
  function check(body,name,parts) {
    let after=0;
    for(const part of parts) {
      const at=body?.indexOf(part,after)??-1;
      if(at<0)throw Error('Unmapped SQLite compaction '+name+': '+part);
      after=at+part.length;
    }
  }
  check(bodies.get('databaseStorageBytes'),'size',['statSync(path).size','statSync(`${path}-wal`, { throwIfNoEntry: false })?.size']);
  const run=bodies.get('runCompaction');
  check(run,'worker',[
    'const identity = statSync', 'const beforeBytes = databaseStorageBytes', 'new DatabaseSync(request.path, { timeout: COMPACTION_BUSY_TIMEOUT_MS })',
    'opened.dev !== identity.dev || opened.ino !== identity.ino',"PRAGMA application_id","PRAGMA user_version",
    "PRAGMA synchronous = FULL", "if (checkpointRow.parse(checkpoint.get()).busy !== 0) return { status: 'locked' }",
    'db.exec(request.vacuum)', 'const checkpointPending = checkpointRow.parse(checkpoint.get()).busy !== 0',
    'afterBytes: databaseStorageBytes(request.path)', 'finally { db.close() }', '(code & 0xff) === SQLITE_BUSY',
  ]);
  const request=bodies.get('vacuumStorage');
  check(request,'host',['appId: APPLICATION_ID, version: SCHEMA_VERSION', "sql.text('store/vacuum')", "sql.text('store/checkpoint')", 'new Worker(', "worker.once('exit'", "result.data.status === 'locked'"]);
  const compact=methods.get('compactStorage');
  check(compact,'admission',[
    'if (this.compacting !== undefined) return this.compacting', 'if (this.ready === undefined)',
    'await ready', 'this.assertHealthy()', 'vacuumStorage(this.path, this.sql)', 'this.compacting = undefined',
  ]);
  check(methods.get('afterCompaction'),'write gate',['await this.waitForCompaction()', 'this.assertHealthy()', 'return write()']);
  const values=new Map(vacuum.statements.filter(ts.isVariableStatement)
    .flatMap(node=>[...node.declarationList.declarations]).map(node=>[node.name.getText(),node.initializer]));
  function value(name) {
    const entry=values.get(name);
    if(!entry||!ts.isNumericLiteral(entry))throw Error('Missing original SQLite compaction constant '+name);
    return Number(entry.text);
  }
  function message(body,pattern) {
    const text=body.match(pattern)?.[1];
    if(!text)throw Error('Missing original SQLite compaction diagnostic');
    return rustString(text);
  }
  const notReady=message(compact,/new HarnessError\('([^']+)', 'SESSION_STORAGE_NOT_READY'\)/u);
  const locked=message(request,/new HarnessError\('([^']+)', 'SESSION_STORAGE_LOCKED'\)/u);
  const failed=message(request,/new HarnessError\('([^']+)', 'SESSION_STORAGE_COMPACTION_FAILED'/u);
  const identity=message(run,/throw new Error\('([^']+)'\)/u);
  return `// Generated from the pinned SQLite compaction worker and store barrier.
pub(super) const BUSY_TIMEOUT_MS: u64 = ${value('COMPACTION_BUSY_TIMEOUT_MS')};
pub(super) const NOT_READY: &str = ${notReady};
pub(super) const LOCKED: &str = ${locked};
pub(super) const FAILED: &str = ${failed};
pub(super) const IDENTITY_CHANGED: &str = ${identity};

pub(super) fn is_busy(error: &rusqlite::Error) -> bool {
    error.sqlite_error().is_some_and(|error| error.extended_code & 0xff == ${value('SQLITE_BUSY')})
}
`;
}
