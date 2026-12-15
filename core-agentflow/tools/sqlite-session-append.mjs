import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const sqliteAppendSource='packages/session/session-persistence-sqlite/src/sqlite.ts';
export const appendStorageSource='packages/session/session-persistence/src/storage-contract.ts';
export const sqliteHeaderSource='packages/session/session-persistence-sqlite/src/codec.ts';
export const sqliteAppendTarget='runtime/src/sqlite_sessions/write_contract.rs';

export function sqliteSessionAppend(sources) {
  const get=path=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const store=get(sqliteAppendSource), contract=get(appendStorageSource), codec=get(sqliteHeaderSource);
  if(store.parseDiagnostics.length||contract.parseDiagnostics.length||codec.parseDiagnostics.length)throw Error('Invalid SQLite append sources');
  const methods=store.statements.filter(ts.isClassDeclaration).flatMap(cls=>cls.members.filter(ts.isMethodDeclaration));
  const bodies=new Map(methods.map(node=>[node.name.getText(),node.body?.getText().replace(/\s+/gu,' ')]));
  function guard(name,steps) {
    const body=bodies.get(name);
    let from=0;
    for(const step of steps){
      const at=body?.indexOf(step,from)??-1;
      if(at<0)throw Error('Unmapped SQLite append '+name+': '+step);
      from=at+step.length;
    }
  }
  guard('drainCommits', [
    "db.exec('SAVEPOINT batch')", 'this.ensureRow(db, entry.header)', 'assertContiguous(entry.header.id, entry.batch, row.event_count)',
    'this.insertEvents(db, row.head_segment_id, entry.encoded)', "db.exec('RELEASE batch')",
    "db.exec('ROLLBACK TO batch; RELEASE batch')", 'this.route(entry.header.id).then(entry.resolve, entry.reject)',
  ]);
  guard('scheduleCommits', [
    'if (this.commitDrain !== undefined) return', 'this.drainCommits(db).finally(',
    'this.commitDrain = undefined', 'this.commitQueue.length > 0', 'this.scheduleCommits(db)',
  ]);
  guard('takeCommitGroup', [
    'for (const entry of this.commitQueue)', 'count > 0 && events + entry.batch.length > COMMIT_GROUP_MAX_EVENTS',
    'events += entry.batch.length', 'count++', 'this.commitQueue.splice(0, count)',
  ]);
  const groupCap=store.statements.filter(ts.isVariableStatement).flatMap(node=>[...node.declarationList.declarations])
    .find(node=>node.name.getText()==='COMMIT_GROUP_MAX_EVENTS')?.initializer;
  if(!groupCap||!ts.isNumericLiteral(groupCap)||Number(groupCap.text)<1)throw Error('Unmapped SQLite commit group limit');
  guard('insertEvents', [
    "this.statement(db, 'store/insert-event')", 'insert.run(segment, row.seq, row.type, row.time, row.surface_op, row.source_seqs, row.ignorable, row.codec, row.data)',
    'this.derived.insert(db, segment, row.seq, derived)',
  ]);
  guard('transaction', ['db.exec(`BEGIN ${mode}`)','result = operation()', "db.exec('ROLLBACK')", "db.exec('COMMIT')", 'this.failure = unknownOutcome(commitError)']);
  guard('create', [
    'materializeHeader(header, options?.inheritedEventCount)', 'this.creating.has(meta.id)',
    'await this.stat(meta.id)', 'await this.assertRoutingDatabase()',
    'this.pendingCreates.set(meta.id', 'head: segmentId(randomUUID())',
    "this.admit(meta, 'write', inheritedCount, true)",
  ]);
  guard('admit', ['!created', 'this.acquireWriteLease(header, false)', 'this.pendingCreates.delete(header.id)', 'lease ??= await this.acquireWriteLease(header, true)']);
  guard('ensureRow', [
    'this.row(db, header.id)', 'this.pendingCreates.has(header.id)',
    'this.pendingCreates.get(header.id)', 'this.newSegment(db, pending.head, undefined, 0)',
    'this.insertSession(db, materializeHeader(header, SessionLogOffset(pending.inheritedCount)), head, pending.inheritedCount, [])',
  ]);
  guard('cut', [
    'if (end === 0) return { end: 0 }', 'this.segment(db, source.head_segment_id)',
    'if (end >= tail.base_seq) return { parent: tail, end: end - tail.base_seq }',
    "this.statement(db, 'store/fork-attachment').get(tail.segment_id, end)", 'const within = end - parent.base_seq',
    'within > visible || within > parent.event_count',
  ]);
  guard('createFork', [
    'writer.closeCompletion ?? writer.flush()', 'source.events.slice(source.endSeq)',
    'assertContiguous(header.id, events, source.endSeq)', 'this.acquireWriteLease(header, true)',
    'this.ensureWarm(db, this.parseHeader(source.sessionId, parentRow.header), parentRow, signal)',
    'this.row(db, header.id)', 'this.row(db, source.sessionId)', 'source.endSeq > parent.event_count',
    'this.coldRow(db, source.sessionId) !== undefined', 'this.cut(db, parent, source.endSeq)',
    'this.newSegment(db, segmentId(randomUUID()), cut.parent, cut.end)',
    'this.insertSession(db, header, head, inheritedCount, encoded)', 'await this.route(header.id)',
  ]);
  const prefix=bodies.get('createFork')?.match(/`([^`]+)\$\{source.sessionId\}([^`]+)\$\{source.endSeq\}([^`]+)`, 'SESSION_FORK_PREFIX_NOT_PERSISTED'/u)?.slice(1);
  const chain=bodies.get('cut')?.match(/new HarnessError\('([^']+)', 'SESSION_STORAGE_CORRUPT'\)/u)?.[1];
  const offset=bodies.get('cut')?.match(/within > parent.event_count\) throw new HarnessError\('([^']+)'/u)?.[1];
  if(!prefix||!chain||!offset)throw Error('Unmapped SQLite fork errors');
  guard('materialize', [
    'this.pendingCreates.get(header.id)', 'await this.commit(db, () => { this.ensureRow(db, header) })',
    'this.pendingCreates.delete(header.id)', 'await this.route(header.id)',
  ]);
  const header=codec.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='materializeHeader')?.body?.getText();
  const seeded=header?.match(/if \(metadata.isSeeded && inheritedEventCount === undefined\) throw new Error\('([^']+)'\)/u)?.[1];
  const unseeded=header?.match(/if \(!metadata.isSeeded && cut !== 0\) throw new Error\('([^']+)'\)/u)?.[1];
  if(!seeded||!unseeded)throw Error('Unmapped initial SQLite Session inheritance');
  const contiguous=contract.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='assertContiguous')?.body?.getText();
  if(!contiguous?.includes('event.seq !== cursor + index'))throw Error('Unmapped SQLite suffix check');
  const unknown=store.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='unknownOutcome')?.body?.getText()
    .match(/new HarnessError\('([^']+)', 'SESSION_STORAGE_UNKNOWN'/u)?.[1];
  const publication=bodies.get('route')?.match(/new HarnessError\('([^']+)', 'SESSION_STORAGE_PUBLICATION'/u)?.[1];
  if(!unknown||!publication)throw Error('Unmapped SQLite append errors');
  return `// Generated from the pinned SQLite append and storage contracts.
pub(super) const UNKNOWN_COMMIT: &str = ${rustString(unknown)};
pub(super) const PUBLICATION: &str = ${rustString(publication)};

pub(super) const BAD_SEGMENT_CHAIN: &str = ${rustString(chain)};
pub(super) const BAD_SEGMENT_OFFSET: &str = ${rustString(offset)};

pub(super) fn fork_prefix_error(parent: &str, end: i64) -> String {
    format!("{}{parent}{}{end}{}", ${prefix.map(rustString).join(', ')})
}

pub(super) fn check_inherited(seeded: bool, count: Option<u64>) -> super::Result<i64> {
    if seeded && count.is_none() {
        return Err(${rustString(seeded)}.into());
    }
    let count = count.unwrap_or(0);
    if !seeded && count != 0 {
        return Err(${rustString(unseeded)}.into());
    }
    super::super::count(i64::try_from(count)?)
}

pub(super) fn commit_group_count(batches: impl Iterator<Item = usize>) -> usize {
    let (mut events, mut count) = (0usize, 0);
    for size in batches {
        let next = events.saturating_add(size);
        if count > 0 && next > ${Number(groupCap.text)} {
            break;
        }
        events = next;
        count += 1;
    }
    count
}

pub(super) fn check_contiguous(
    id: &str, cursor: i64, sequences: impl Iterator<Item = i64>,
) -> super::Result<()> {
    for (index, seq) in sequences.enumerate() {
        let expected = cursor.checked_add(index as i64).ok_or("event sequence overflow")?;
        if seq != expected {
            return Err(format!("append seq mismatch for \\"{id}\\": expected {expected} at index {index}, got {seq}").into());
        }
    }
    Ok(())
}
`;
}
