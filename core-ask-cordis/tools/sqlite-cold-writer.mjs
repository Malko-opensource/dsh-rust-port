import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const coldWriterSource='packages/session/session-persistence-sqlite/src/cold.ts';
export const coldWriterStore='packages/session/session-persistence-sqlite/src/sqlite.ts';
export const coldWriterTarget='runtime/src/sqlite_sessions/cold_write_contract.rs';

export function sqliteColdWriter(sources) {
  const parse=path=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const cold=parse(coldWriterSource),store=parse(coldWriterStore);
  if(cold.parseDiagnostics.length||store.parseDiagnostics.length)throw Error('Invalid SQLite cold archive sources');
  const functionBody=cold.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='archiveSession')?.body?.getText().replace(/\s+/gu,' ');
  const methods=new Map(store.statements.filter(ts.isClassDeclaration)
    .flatMap(cls=>cls.members.filter(ts.isMethodDeclaration))
    .map(node=>[node.name.getText(),node.body?.getText().replace(/\s+/gu,' ')]));
  function guard(body,name,parts){
    let after=0;
    for(const part of parts){
      const at=body?.indexOf(part,after)??-1;
      if(at<0)throw Error('Unmapped SQLite cold archive '+name+': '+part);
      after=at+part.length;
    }
  }
  guard(functionBody,'publish',[
    'materializeHeader(header, inheritedCount)', 'storedHeader.isSeeded ? { inheritedEventCount: inheritedCount }',
    'for await (const event of history)', 'bytes > MAX_ARCHIVE_BYTES', 'count !== eventCount', 'compress(text',
    "open(staging, 'wx', 0o600)", 'file.writeFile(compressed)', 'file.sync()',
    'publishNewFileWin32(staging, destination)', 'link(staging, destination)',
    'parent.sync()', "createHash('sha256').update(compressed)",
  ]);
  guard(methods.get('scheduleArchive'),'schedule',[
    'await this.rebuilding', 'let after = 0', 'const cutoff = Date.now() - age',
    "this.statement(db, 'cold/candidates').all(after, cutoff, cutoff, ARCHIVE_BATCH)",
    'after = candidate.session_key', 'await this.archiveCandidate(db, candidate, signal)',
    'candidates.length < ARCHIVE_BATCH', 'after = 0', 'delay(ARCHIVE_INTERVAL_MS',
  ]);
  const evict=methods.get('archiveCandidate');
  guard(evict,'evict',[
    'handle.id === id', 'await archiveSession(this.archiveDirectory', 'archive === undefined',
    'await this.acquireWriteLease(header, false)', 'await this.commit(db, () =>',
    'handle.id === id', "this.statement(db, 'cold/record').run(",
    'result.changes === 0', "this.statement(db, 'cold/evict').run(candidate.head_segment_id).changes !== candidate.event_count",
    'await lease?.release()', '!retained && this.failure === undefined', 'this.removeArchive(archive.archive)',
  ]);
  const compression=functionBody.match(/constants.ZSTD_c_compressionLevel\]: (\d+)/u)?.[1];
  const checksum=functionBody.match(/constants.ZSTD_c_checksumFlag\]: ([01])/u)?.[1];
  const changed=evict.match(/new HarnessError\('([^']+)', 'SESSION_STORAGE_CORRUPT'\)/u)?.[1];
  const max=store.statements.filter(ts.isVariableStatement).flatMap(node=>[...node.declarationList.declarations])
    .find(node=>node.name.getText()==='ARCHIVE_BATCH')?.initializer;
  if(!compression||checksum===undefined||!changed||!max||!ts.isNumericLiteral(max))throw Error('Unmapped SQLite cold archive settings');
  return `// Generated from the pinned SQLite archive writer and scheduler.
pub(super) const ARCHIVE_BATCH: usize = ${Number(max.text)};
pub(super) const ARCHIVE_COMPRESSION: i32 = ${Number(compression)};
pub(super) const ARCHIVE_CHECKSUM: bool = ${checksum==='1'};
pub(super) const EVICTION_CHANGED: &str = ${rustString(changed)};
`;
}
