import ts from 'typescript';

export const sqliteRoot='packages/session/session-persistence-sqlite';
export const sqlPrefix=sqliteRoot+'/resources/sql/';
export function sessionSql(sources, files) {
  function declarations(module){
    const path=sqliteRoot+'/src/'+module+'.ts';
    const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
    return new Map(tree.statements.filter(ts.isVariableStatement).flatMap(s=>
      s.declarationList.declarations.map(d=>[d.name.getText(tree),d.initializer])));
  }
  const unwrap=n=>ts.isAsExpression(n)||ts.isSatisfiesExpression(n)||ts.isParenthesizedExpression(n)?unwrap(n.expression):n;
  function strings(n){
    const v=unwrap(n);
    if(!ts.isArrayLiteralExpression(v)||!v.elements.every(ts.isStringLiteral))throw Error('expected literal string tuple');
    return v.elements.map(s=>s.text);
  }
  const readerPath=sqliteRoot+'/src/sql.ts';
  const reader=ts.createSourceFile(readerPath,sources.get(readerPath).toString(),ts.ScriptTarget.Latest,true);
  const clazz=reader.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text==='SqlFiles');
  const method=clazz?.members.find(n=>ts.isMethodDeclaration(n)&&n.name.getText(reader)==='text');
  const reads=[];
  function visit(node){
    if(ts.isCallExpression(node)&&node.expression.getText(reader)==='readFileSync')reads.push(node);
    ts.forEachChild(node,visit);
  }
  if(method)visit(method);
  const file=reads[0]?.arguments[0];
  const url=ts.isCallExpression(file??reader)&&file.expression.getText(reader)==='fileURLToPath'?file.arguments[0]:undefined;
  const path=url&&ts.isNewExpression(url)&&url.expression.getText(reader)==='URL'&&url.arguments?.[1]?.getText(reader)==='import.meta.url'?url.arguments[0]:undefined;
  if(reads.length!==1 || reads[0].arguments[1]?.text!=='utf8' || !path || !ts.isTemplateExpression(path) ||
     path.head.text!=='../resources/sql/' || path.templateSpans.length!==1 ||
     path.templateSpans[0].literal.text!=='.sql' || path.templateSpans[0].expression.getText(reader)!==method.parameters[0]?.name.getText(reader)){
    throw Error('unsupported SQLite resource read');
  }
  const names=strings(declarations('sql').get('SQL_FILES'));
  if(new Set(names).size!==names.length || names.some(s=>!/^([a-z0-9-]+\/)+[a-z0-9-]+$/.test(s))) throw Error('invalid SQL file identity');
  const paths=names.map(n=>sqlPrefix+n+'.sql');
  if(files.size!==names.length||!paths.every(p=>files.has(p)))throw Error('SQL file registry differs from packaged inventory');
  const variant=n=>n.split(/[-/]/).map(word=>word[0].toUpperCase()+word.slice(1)).join('');
  if(new Set(names.map(variant)).size!==names.length)throw Error('ambiguous Rust SQL variants');
  const constants=new Map();
  function number(n){
    const v=unwrap(n);
    if(ts.isNumericLiteral(v))return Number(v.text);
    if(ts.isIdentifier(v) && constants.has(v.text))return constants.get(v.text);
    if(ts.isBinaryExpression(v)){
      if(v.operatorToken.kind===ts.SyntaxKind.PlusToken)return number(v.left)+number(v.right);
      if(v.operatorToken.kind===ts.SyntaxKind.AsteriskToken)return number(v.left)*number(v.right);
    }
    throw Error('unsupported SQLite constant expression');
  }
  const sqliteFile=sqliteRoot+'/src/sqlite.ts';
  const sqliteTree=ts.createSourceFile(sqliteFile,sources.get(sqliteFile).toString(),ts.ScriptTarget.Latest,true);
  const warm=sqliteTree.statements.filter(ts.isClassDeclaration).flatMap(c=>Array.from(c.members)).find(m=>ts.isMethodDeclaration(m)&&m.name.getText(sqliteTree)==='warm');
  const delays=[];
  function visitWarm(n){if(ts.isCallExpression(n)&&n.expression.getText(sqliteTree)==='delay')delays.push(n);ts.forEachChild(n,visitWarm);}
  if(warm)visitWarm(warm);
  if(delays.length!==1)throw Error('unsupported archive lease retry');
  const retry=number(delays[0].arguments[0]);
  const fields=[
    ['schema','i64',['APPLICATION_ID','SCHEMA_VERSION']],['codec','u64',['SQLITE_SESSION_FORMAT_VERSION']],
    ['row','i64',['EVENT_CODEC_JSON','EVENT_CODEC_ZSTD','EVENT_CODEC_UNREADABLE']],
    ['row','usize',['COMPRESS_MIN_LENGTH']], ['migrations/frames','i64',['FRAME_CODEC_ZSTD']], ['cold','i64',['EVENT_CODEC_COLD']],['cold','usize',['MAX_ARCHIVE_BYTES','MAX_COMPRESSED_BYTES']],
    ['sqlite','u64',['BUSY_TIMEOUT_MS','ARCHIVE_INTERVAL_MS','REBUILD_BUSY_RETRY_MS']], ['derive','i64',['REBUILD_CHUNK_EVENTS']],
  ];
  const output=['// Generated from the pinned SQLite Session registry and storage declarations.',
    'pub const WARM_RETRY_MS: u64 = '+retry+';', '#[derive(Debug, Clone, Copy, PartialEq, Eq)]','pub enum SqlFile {',...names.map(n=>'    '+variant(n)+','),'}',
    'pub const SQL_FILES: &[SqlFile] = &[',...names.map(n=>'    SqlFile::'+variant(n)+','),'];',
    'impl SqlFile {','    pub fn name(self) -> &\'static str { match self {',
    ...names.map(n=>'        Self::'+variant(n)+' => '+JSON.stringify(n)+','),'    }}',
    '    pub fn text(self) -> Result<&\'static str,String> {',
    '        let name=self.name();',
    '        let path=format!("'+sqlPrefix+'{name}.sql");',
    '        crate::package_resources::bytes(&path).ok().and_then(|b|std::str::from_utf8(b).ok()).ok_or_else(||format!("SQL file \\"resources/sql/{name}.sql\\" of the SQLite Session persistence package cannot be read"))',
    '    }','}'];
  for(const [file,type,keys] of fields){
    const vars=declarations(file);
    for(const k of keys){
      const value=number(vars.get(k));
      if(!Number.isSafeInteger(value)||value<0)throw Error('invalid SQLite constant '+k);
      constants.set(k,value);output.push('pub const '+k+': '+type+' = '+value+';');
    }
  }
  for(const [module,key] of [['migrations/frames','FRAME_TABLES'],['migrations/cold','V2_TABLES']]){
    output.push('pub const '+key+': &[&str] = &['+strings(declarations(module).get(key)).map(n=>JSON.stringify(n)).join(', ')+'];');
  }
  function property(node,name){
    if(!ts.isObjectLiteralExpression(node))throw Error('expected SQLite object literal');
    const prop=node.properties.find(p=>ts.isPropertyAssignment(p) && p.name.getText()===name);
    if(!prop)throw Error('missing SQLite property '+name);
    return prop.initializer;
  }
  const zstd=property(declarations('row').get('ZSTD_OPTIONS'),'params');
  const level=number(property(zstd,'[constants.ZSTD_c_compressionLevel]'));
  const checksum=number(property(zstd,'[constants.ZSTD_c_checksumFlag]'));
  if(!Number.isInteger(level)||![0,1].includes(checksum))throw Error('unsupported row compression options');
  output.push('pub const ROW_COMPRESSION_LEVEL: i32 = '+level+';',
    'pub const ROW_CHECKSUM: bool = '+Boolean(checksum)+';');
  const unreadable=declarations('migrations/frames').get('UNREADABLE_TYPE');
  if(!ts.isStringLiteral(unreadable))throw Error('expected unreadable event type');
  output.push('pub const UNREADABLE_TYPE: &str = '+JSON.stringify(unreadable.text)+';');
  const migrations=declarations('migrations/index').get('MIGRATIONS');
  if(!ts.isArrayLiteralExpression(migrations))throw Error('expected ordered migration list');
  const steps=migrations.elements.map(ref=>{
    if(!ts.isIdentifier(ref)||!['frames','cold'].includes(ref.text))throw Error('unhandled SQLite migration');
    const definition=declarations('migrations/'+ref.text).get(ref.text);
    return [number(property(definition,'from')),number(property(definition,'to')),variant(ref.text)];
  });
  if(!steps.length || steps.at(-1)[1]!==constants.get('SCHEMA_VERSION') ||
    steps.some(([from,to],i)=>from>=to || !Number.isSafeInteger(to) || i>0&&steps[i-1][1]!==from))throw Error('incomplete SQLite migration sequence');
  output.push('#[derive(Clone,Copy)]','pub enum Migration { Frames, Cold }',
    'pub const MIGRATIONS: &[(i64,i64,Migration)] = &[',
    ...steps.map(([from,to,name])=>'    ('+from+','+to+',Migration::'+name+'),'),'];');
  output.push('pub const TABLES: &[&str] = &['+strings(declarations('schema').get('TABLES')).map(n=>JSON.stringify(n)).join(', ')+'];','');
  return {paths,code:output.join('\n')};
}
