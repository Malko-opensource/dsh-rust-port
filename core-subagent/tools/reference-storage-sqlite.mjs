import assert from 'node:assert/strict';
import { mkdir, mkdtemp, open, rm } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { runInNewContext } from 'node:vm';
import { evaluateDeclarations } from './reference-declarations.mjs';
import { sqliteRoot, kvBackendPath } from './storage-sqlite.mjs';

function failure(error) {
  if (error.name === 'StorageError') return {storage:error.code,message:error.message};
  if (error.message.startsWith('kv ')) return {caller:error.message};
  return {failed:true};
}

async function observe(Backend, DatabaseSync, input) {
  const db = new Backend({path:input.path,journalMode:input.mode});
  try {
    try { await db.ready; } catch (error) { return [failure(error)]; }
    const output = [null], units = new Map();
    for (const spec of input.ops) {
      const unit = units.get(spec.handle);
      try {
        let result = null;
        switch (spec.op) {
          case 'open': units.set(spec.handle,await db.kv.open({
            name:spec.name,version:spec.version,compatibleVersions:spec.compatible,
            tables:spec.tables,hasGlobal:spec.global,
          })); break;
          case 'close': await unit.close(); break;
          case 'put': await unit.putRecord(spec.table,spec.key,spec.value); break;
          case 'delete': await unit.deleteRecord(spec.table,spec.key); break;
          case 'deleteMany': await unit.deleteRecords(spec.table,spec.keys); break;
          case 'global': await unit.setGlobal(spec.value); break;
          case 'load': result=await unit.loadAll(); break;
          case 'stamp': {
            const other=new DatabaseSync(input.path);
            try { result=other.prepare('SELECT version FROM units WHERE name = ?').get(spec.name).version; }
            finally { other.close(); }
            break;
          }
          case 'shutdown': await db.close(); break;
          default: throw Error('unknown SQLite fixture operation '+spec.op);
        }
        output.push(result);
      } catch(error) { output.push(failure(error)); }
    }
    return JSON.parse(JSON.stringify(output));
  } finally { await db.close(); }
}

export async function compareStorageSqlite(adapted, run) {
  const { DatabaseSync } = await import('node:sqlite');
  const context = {DatabaseSync,mkdir,open,dirname,resolve};
  evaluateDeclarations(adapted,{
    'packages/storage/storage/src/error.ts':['StorageError'],
    [kvBackendPath]:['UNIT_NAME_RE'],
    [sqliteRoot+'schema.ts']:['STORAGE_SQLITE_SCHEMA_VERSION','createDatabaseFile','openDatabase','configureDatabase','recordTableName'],
    [sqliteRoot+'unit.ts']:['SqliteKvUnit'],
    [sqliteRoot+'index.ts']:['SqliteStorageBackend'],
  },context);
  const Backend=runInNewContext('SqliteStorageBackend',context);
  const folder=await mkdtemp(join(tmpdir(),'port-domain-kv-'));
  const unit=(overrides={})=>({op:'open',handle:'u',name:'test_unit',version:3,compatible:[2],tables:['items','other'],global:true,...overrides});
  const act=(op,fields={})=>({op,handle:'u',table:'items',...fields});
  const stamp=()=>({op:'stamp',name:'test_unit'});
  const put=(key,value)=>act('put',{key,value});
  const common=[
    unit(),unit({handle:'duplicate'}),unit({name:'bad-name'}),unit({tables:['quote"table'],name:'valid'}),
    act('load'),put('__proto__',{field:[true,null,'한글']}),put('constructor',0),
    act('global',{value:{last:1}}),act('load'),act('deleteMany',{keys:[]}),
    act('deleteMany',{keys:['constructor','absent','constructor']}),act('load'),
    unit({name:'second',handle:'second',global:false}),act('global',{handle:'second',value:true}),
    act('delete',{handle:'second',table:'missing',key:'x'}),act('load',{handle:'second'}),
    act('close'),act('close'),act('load'),unit({handle:'reopened'}),act('close'),
    act('load',{handle:'reopened'}),act('shutdown'),act('close',{handle:'reopened'}),
    act('load',{handle:'second'}),unit({name:'third'}),act('shutdown'),
  ];
  const seeds=`PRAGMA user_version=1; CREATE TABLE units (name TEXT PRIMARY KEY,version INTEGER NOT NULL) STRICT;
    INSERT INTO units VALUES ('test_unit',2); CREATE TABLE u_test_unit_items (key TEXT PRIMARY KEY,value TEXT NOT NULL) STRICT;
    INSERT INTO u_test_unit_items VALUES ('a','1'),('b','2');`;
  const cases=[
    {memory:true,mode:'wal',ops:common},
    ...['wal','delete','truncate','persist'].map(mode=>({mode,ops:common})),
    {seed:'PRAGMA user_version=-1',ops:[]}, {seed:'PRAGMA user_version=42',ops:[]},
    {seed:'CREATE TABLE blocker (x); CREATE INDEX unit_globals ON blocker(x);',ops:[]},
    {seed:seeds,ops:[unit({version:8,compatible:[]}),unit(),act('load'),act('delete',{key:'missing'}),stamp(),
      act('deleteMany',{keys:['missing','missing']}),stamp(),act('global',{value:null}),stamp(),act('load')]},
    ...['ABORT','ROLLBACK'].map(action=>({seed:seeds+`
       CREATE TRIGGER fail_stamp BEFORE UPDATE ON units WHEN EXISTS (SELECT 1 FROM u_test_unit_items WHERE key='bad')
       BEGIN SELECT RAISE(${action},'stamp blocked'); END;
       CREATE TRIGGER fail_delete BEFORE DELETE ON u_test_unit_items WHEN OLD.key='b' BEGIN SELECT RAISE(${action},'delete blocked'); END;`,
       ops:[unit(),put('bad',4),stamp(),act('load'),act('deleteMany',{keys:['a','b']}),stamp(),act('load'),
         put('ok',8),stamp(),act('load')]})),
    {seed:seeds+"UPDATE u_test_unit_items SET value='{' WHERE key='b';",ops:[unit(),act('load')]},
  ];
  function inspect(path) {
    const db=new DatabaseSync(path);
    try {
      const tables=db.prepare("SELECT name,sql FROM sqlite_schema WHERE type = 'table' ORDER BY name").all();
      return JSON.parse(JSON.stringify({
        format:db.prepare('PRAGMA user_version').get(), journal:db.prepare('PRAGMA journal_mode').get(),
        tables:tables.map(({name,sql})=>({name,sql,rows:db.prepare('SELECT * FROM "'+name.replaceAll('"','""')+'" ORDER BY 1').all()})),
      }));
    } finally { db.close(); }
  }
  try {
    const expected=[], inputs=[], files=[];
    for (const [i,c] of cases.entries()) {
      const origin=c.memory?':memory:':join(folder,'source',String(i),'store.sqlite');
      const target=c.memory?':memory:':join(folder,'rust',String(i),'store.sqlite');
      for(const path of [origin,target]) if (c.seed) {
        await mkdir(dirname(path),{recursive:true});
        const db=new DatabaseSync(path);
        try { db.exec(c.seed); } finally { db.close(); }
      }
      const input={path:target,mode:c.mode??'wal',ops:c.ops};
      const reference=await observe(Backend,DatabaseSync,{...input,path:origin});
      for(const value of reference) if(value?.storage==='version-mismatch') value.message=value.message.replace(origin,target);
      expected.push(reference); inputs.push(input);
      if(!c.memory) files.push([origin,target]);
    }
    assert.deepEqual(run(inputs),expected);
    for(const [origin,target] of files) assert.deepEqual(inspect(target),inspect(origin));
    return {scenarios:cases.length,observations:expected.reduce((n,rows)=>n+rows.length,0),diskComparisons:files.length};
  } finally { await rm(folder,{recursive:true,force:true}); }
}
