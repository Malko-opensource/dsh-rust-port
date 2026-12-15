import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const sqliteRoot='packages/storage/storage-sqlite/src/';
export const kvBackendPath='packages/storage/storage/src/backend.ts';
export const workspaceSpecPath='packages/workspace/workspace/src/spec.ts';

export function storageSql(sources) {
  const parse=path=>{
    const tree=ts.createSourceFile(path,sources.get(path).toString('utf8'),ts.ScriptTarget.Latest,true);
    if (tree.parseDiagnostics.length) throw Error('Invalid SQLite input '+path);
    return tree;
  };
  const sql=[], codes=[];
  function check(condition,label){if(!condition)throw Error('Unsupported SQLite contract: '+label);}
  function walk(node,fn){fn(node);ts.forEachChild(node,c=>walk(c,fn));}
  function variable(tree,name) {
    return tree.statements.filter(ts.isVariableStatement).flatMap(n=>[...n.declarationList.declarations])
      .find(d=>d.name.getText(tree)===name)?.initializer;
  }
  function chunks(node,bindings) {
    if (ts.isStringLiteralLike(node)) return node.text;
    check(ts.isTemplateExpression(node),'SQL literal');
    let result=node.head.text;
    for (const span of node.templateSpans) {
      const name=span.expression.getText();
      check(Object.hasOwn(bindings,name),name);
      result+=bindings[name]+span.literal.text;
    }
    return result;
  }
  function statements(tree, owner, bindings) {
    const result=[];
    walk(owner,node=>{
      if (!ts.isCallExpression(node) || !['db.exec','db.prepare','this.db.exec','this.db.prepare'].includes(node.expression.getText(tree))) return;
      check(node.arguments.length===1,'statement arity');
      result.push(chunks(node.arguments[0],bindings).trim());
    });
    return result;
  }
  function register(names,statements) {
    check(names.length===statements.length,names.join(', '));
    for (const [[name,prefix],value] of names.map((v,i)=>[v,statements[i]])) {
      check(value.startsWith(prefix),name);
      sql.push('pub(super) const '+name+': &str = '+rustString(value)+';');
    }
  }
  function named(tree,name){return tree.statements.find(n=>n.name?.getText(tree)===name);}
  const schema=parse(sqliteRoot+'schema.ts'), plugin=parse(sqliteRoot+'index.ts'), unit=parse(sqliteRoot+'unit.ts');
  const version=variable(schema,'STORAGE_SQLITE_SCHEMA_VERSION');
  check(version && ts.isNumericLiteral(version),'schema version');
  const alias=named(schema,'JournalMode');
  check(alias && ts.isTypeAliasDeclaration(alias) && ts.isUnionTypeNode(alias.type),'journal modes');
  const modes=alias.type.types.map(n=>ts.isLiteralTypeNode(n)&&ts.isStringLiteral(n.literal)&&n.literal.text);
  check(new Set(modes).size===modes.length && modes.every(m=>['wal','delete','truncate','persist'].includes(m)),'validated journal modes');
  const open=named(schema,'openDatabase');
  let directoryMode, fileMode;
  const parseMode=node=>{
    check(node && ts.isNumericLiteral(node) && /^0o[0-7]{3}$/.test(node.getText(schema)), 'permission bits');
    return node.getText(schema);
  };
  walk(open,node=>{
    if(ts.isCallExpression(node) && node.expression.getText(schema)==='mkdir') {
      const options=node.arguments[1];
      check(ts.isObjectLiteralExpression(options),'directory options');
      const fields=new Map(options.properties.map(p=>[p.name.getText(schema),p.initializer]));
      check(fields.get('recursive')?.kind===ts.SyntaxKind.TrueKeyword,'recursive directory creation');
      directoryMode=parseMode(fields.get('mode'));
    }
  });
  walk(named(schema,'createDatabaseFile'),node=>{
    if(ts.isCallExpression(node) && node.expression.getText(schema)==='open') {
      check(ts.isStringLiteral(node.arguments[1]) && node.arguments[1].text==='wx','exclusive file creation');
      fileMode=parseMode(node.arguments[2]);
    }
  });
  check(directoryMode && fileMode,'database creation modes');
  const fn=named(schema,'recordTableName');
  check(fn.body.statements.length===1 && ts.isReturnStatement(fn.body.statements[0]),'physical name');
  const naming=chunks(fn.body.statements[0].expression,{unit:'{unit}',table:'{table}'});
  check(naming==='u_{unit}_{table}','identifier interpolation');
  const stmt=statements(schema,named(schema,'configureDatabase'),{'journalMode.toUpperCase()':'{mode}',STORAGE_SQLITE_SCHEMA_VERSION:version.text});
  register([['FOREIGN_KEYS','PRAGMA foreign_keys'],['JOURNAL','PRAGMA journal_mode'],['FORMAT','PRAGMA user_version'],
    ['CREATE_UNITS','CREATE TABLE IF NOT EXISTS units'],['CREATE_GLOBALS','CREATE TABLE IF NOT EXISTS unit_globals'],['STAMP_FORMAT','PRAGMA user_version']],stmt);
  const storage=named(plugin,'SqliteStorageBackend');
  const materialize=storage.members.find(n=>n.name?.getText(plugin)==='materializeUnit');
  register([['UNIT_VERSION','SELECT version'],['NEW_UNIT','INSERT INTO units'],['CREATE_TABLE','CREATE TABLE IF NOT EXISTS']],
    statements(plugin,materialize,{'recordTableName(descriptor.name, table)':'{physical}'}));
  const handle=named(unit,'SqliteKvUnit');
  register([['PUT','INSERT INTO'],['REMOVE','DELETE FROM'],['ROWS','SELECT key, value'],['PUT_GLOBAL','INSERT INTO unit_globals'],['GLOBAL','SELECT value FROM unit_globals']],
    statements(unit,handle.members.find(ts.isConstructorDeclaration),{physical:'{physical}'}));
  register([['BEGIN','BEGIN IMMEDIATE'],['STAMP_UNIT','UPDATE units'],['COMMIT','COMMIT'],['ROLLBACK','ROLLBACK']],
    statements(unit,handle.members.find(n=>n.name?.getText(unit)==='write'),{}));
  for(const tree of [schema,plugin,unit])walk(tree,node=>{
    if(ts.isNewExpression(node)&&node.expression.getText(tree)==='StorageError') {
      check(ts.isStringLiteral(node.arguments[0]),'storage error');
      codes.push(node.arguments[0].text);
    }
  });
  const backend=parse(kvBackendPath);
  check(variable(backend,'UNIT_NAME_RE')?.getText(backend)==='/^[a-z][a-z0-9_]*$/','identifier predicate');
  const spec=parse(workspaceSpecPath), domain=variable(spec,'workspaceDomainSpec');
  check(ts.isCallExpression(domain)&&domain.expression.getText(spec)==='defineDomain'&&ts.isObjectLiteralExpression(domain.arguments[0]),'workspace descriptor');
  const properties=new Map(domain.arguments[0].properties.map(p=>[p.name.getText(spec),p.initializer]));
  const ws=properties.get('name'), ver=properties.get('version'), tables=properties.get('tables');
  check(ts.isStringLiteral(ws)&&ts.isNumericLiteral(ver)&&!properties.has('compatibleVersions')&&properties.has('global')&&
    ts.isObjectLiteralExpression(tables)&&tables.properties.length===1,'workspace storage surface');
  const table=tables.properties[0].name.getText(spec);
  const variant=m=>m[0].toUpperCase()+m.slice(1);
  return ['// Generated from the pinned database, unit and workspace declarations.',
    '#[cfg(unix)] pub(super) const DIR_MODE: u32 = '+directoryMode+';',
    '#[cfg(unix)] pub(super) const FILE_MODE: u32 = '+fileMode+';',
    'pub(super) const VERSION: i64 = '+version.text+';',
    'pub(crate) const WORKSPACE: &str = '+rustString(ws.text)+';',
    'pub(crate) const WORKSPACE_TABLE: &str = '+rustString(table)+';',
    'pub(crate) const WORKSPACE_VERSION: i64 = '+ver.text+';',
    'pub(super) fn physical(unit: &str, table: &str) -> String { format!('+rustString(naming)+') }',
    ...[...new Set(codes)].map(c=>'pub(super) const '+c.toUpperCase().replaceAll('-','_')+': &str = '+rustString(c)+';'),
    ...sql,'#[derive(Clone, Copy, Debug, PartialEq, Eq)]','pub enum JournalMode { '+modes.map(variant).join(', ')+' }',
    'impl JournalMode {','    pub fn parse(name: &str) -> Option<Self> { match name {',
    ...modes.map(m=>'        '+rustString(m)+' => Some(Self::'+variant(m)+'),'),
    '        _ => None,','    } }','    pub(super) fn sql(self) -> String { JOURNAL.replace("{mode}", match self {',
    ...modes.map(m=>'        Self::'+variant(m)+' => '+rustString(m.toUpperCase())+','),
    '    }) }','}',''].join('\n');
}
