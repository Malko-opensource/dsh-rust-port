import ts from 'typescript';

export const bufferSource='packages/session/session-persistence-sqlite/src/buffer.ts';
export const bufferStore='packages/session/session-persistence-sqlite/src/sqlite.ts';
export const bufferTarget='runtime/src/sqlite_sessions/buffer_contract.rs';

export function sqliteLiveBuffer(sources) {
  const parse=path=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const tree=parse(bufferSource), store=parse(bufferStore);
  const buffer=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='LiveWriteBuffer');
  if(tree.parseDiagnostics.length||store.parseDiagnostics.length||!buffer)throw Error('Missing original SQLite buffer');
  function guard(name,parts) {
    const method=buffer.members.find(node=>ts.isMethodDeclaration(node)&&node.name.getText()===name);
    const body=method?.body?.getText().replace(/\s+/gu,' ');
    let after=0;
    for(const part of parts){
      const at=body?.indexOf(part,after)??-1;
      if(at<0)throw Error('Unmapped SQLite live buffer '+name+': '+part);
      after=at+part.length;
    }
  }
  guard('append',[
    'this.events.push(...events)', 'this.paused || !this.options.canSchedule()',
    'this.events.length >= this.options.maxEvents', 'this.timer === undefined',
    'this.timer = setTimeout(', 'this.options.delayMs',
  ]);
  guard('drain',['this.draining !== undefined', 'this.cancelTimer()', 'this.paused = false', 'this.draining = this.commit()', 'this.events.length > 0 && !this.paused']);
  guard('commit', [
    'this.events.length > 0', 'this.options.enqueue(', 'this.events.splice(0, this.options.maxEvents)',
    'this.options.persist(batch)', 'this.options.retry(error)', 'this.events = batch.concat(this.events)', 'this.paused = true',
  ]);
  const handle=store.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='SqliteSessionHandle');
  const source=handle?.getText().replace(/\s+/gu,' ');
  const behavior=[
    "error.code === 'SESSION_STORAGE_PUBLICATION'", 'this.failure = error return false',
    'this.failure === undefined && this.closing === undefined', 'await this.drainLive()',
    'while (this.buffer.length > 0) await this.drainLive()', 'await this.store.append(this.header, batch)',
    'await this.store.materialize(this.header)', 'const drained = this.drainLive()',
    'this.closed = true', 'await this.release()',
  ];
  let from=0;
  for(const part of behavior){
    const at=source?.indexOf(part,from)??-1;
    if(at<0)throw Error('Unmapped SQLite live handle: '+part);
    from=at+part.length;
  }
  const constants=new Map(store.statements.filter(ts.isVariableStatement)
    .flatMap(node=>[...node.declarationList.declarations]).map(node=>[node.name.getText(),node.initializer]));
  function integer(name) {
    const value=constants.get(name);
    if(!value||!ts.isNumericLiteral(value)||Number(value.text)<1)throw Error('Unmapped SQLite live buffer limit '+name);
    return Number(value.text);
  }
  return `// Generated from the pinned SQLite live write buffer.
pub(super) const BATCH_DELAY_MS: u64 = ${integer('LIVE_WRITE_BATCH_MAX_DELAY_MS')};
pub(super) const MAX_EVENTS: usize = ${integer('LIVE_WRITE_BATCH_MAX_EVENTS')};
`;
}
