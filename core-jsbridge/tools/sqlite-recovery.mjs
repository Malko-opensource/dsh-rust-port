import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const recoverySource='packages/session/session-persistence-sqlite/src/sqlite.ts';
export const recoveryTarget='runtime/src/sqlite_sessions/recovery_contract.rs';

export function sqliteRecovery(bytes) {
  const tree=ts.createSourceFile(recoverySource,bytes.toString(),ts.ScriptTarget.Latest,true);
  if(tree.parseDiagnostics.length)throw Error('Invalid original SQLite recovery source');
  const functions=new Map(tree.statements.filter(ts.isFunctionDeclaration)
    .map(node=>[node.name?.text,node.body?.getText().replace(/\s+/gu,' ')]));
  const methods=new Map(tree.statements.filter(ts.isClassDeclaration)
    .flatMap(cls=>cls.members.filter(ts.isMethodDeclaration))
    .map(node=>[node.name.getText(),node.body?.getText().replace(/\s+/gu,' ')]));
  function guard(body,name,markers){
    let from=0;
    for(const marker of markers){
      const at=body?.indexOf(marker,from)??-1;
      if(at<0)throw Error('Unmapped SQLite recovery '+name+': '+marker);
      from=at+marker.length;
    }
  }
  guard(functions.get('isBusy'),'busy',["typeof code === 'number'",'(code & 0xff) === SQLITE_BUSY']);
  guard(functions.get('isUnreadable'),'damage',["typeof code === 'number'",'[SQLITE_CORRUPT, SQLITE_NOTADB].includes(code & 0xff)']);
  guard(methods.get('initialize'),'initialize',['this.openDatabase()', 'error instanceof ReplaceDatabase', 'await this.setAside()', 'return await this.openDatabase()']);
  guard(methods.get('setAside'),'setAside',[
    '.unreadable-${stamp}', 'this.path}-wal', 'this.path}-shm', 'this.archiveDirectory',
    'await rename(from, to)', "name.endsWith('.json')", 'await rename(join(records, name)',
  ]);
  guard(methods.get('openDatabase'),'openDatabase',[
    'if (isBusy(error)) throw this.lockOutcome(error)', 'if (isUnreadable(error))',
    "this.recovery === 'replace' ? new ReplaceDatabase(corruption) : corruption",
  ]);
  const literals=new Map(tree.statements.filter(ts.isVariableStatement)
    .flatMap(node=>[...node.declarationList.declarations]).map(node=>[node.name.getText(),node.initializer]));
  function code(name) {
    const value=literals.get(name);
    if(!value||!ts.isNumericLiteral(value))throw Error('Missing SQLite recovery code '+name);
    return Number(value.text);
  }
  const unreadable=methods.get('openDatabase')?.match(/`([^`]+)\$\{this.path\}([^`]+)`, error\)/u)?.slice(1);
  const locked=methods.get('lockOutcome')?.match(/`([^`]+)\$\{this.path\}([^`]+)` \+ '([^']+)'/u)?.slice(1);
  if(!unreadable||!locked)throw Error('Unmapped SQLite recovery diagnostic');
  return `// Generated from the pinned SQLite opening and recovery classifications.
pub(super) fn is_busy(error: &rusqlite::Error) -> bool {
    error.sqlite_error().is_some_and(|error| error.extended_code & 0xff == ${code('SQLITE_BUSY')})
}

pub(super) fn is_unreadable(error: &rusqlite::Error) -> bool {
    error.sqlite_error().is_some_and(|error| matches!(error.extended_code & 0xff, ${code('SQLITE_CORRUPT')} | ${code('SQLITE_NOTADB')}))
}

pub(super) fn unreadable_message(path: &str) -> String {
    format!("{}{path}{}", ${unreadable.map(rustString).join(', ')})
}

pub(super) fn locked_message(path: &str) -> String {
    format!("{}{path}{}{}", ${locked.map(rustString).join(', ')})
}
`;
}
