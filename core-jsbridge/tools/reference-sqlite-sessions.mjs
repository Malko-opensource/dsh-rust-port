import assert from 'node:assert/strict';
import {createHash, randomUUID} from 'node:crypto';
import * as fs from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {runInNewContext} from 'node:vm';
import {constants,zstdCompressSync,zstdDecompressSync} from 'node:zlib';
import {z} from 'zod';
import {originalWindowsLease} from './reference-session-leases.mjs';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {projectionReference} from './reference-projection-views.mjs';
import {resourceEvidence} from './resource-evidence.mjs';
import {sqlPrefix,sqliteRoot} from './session-sql.mjs';

function markerReference(adapted,database) {
  const context={z,SessionId:value=>value,SessionPersistence:class {}};
  evaluateDeclarations(adapted,{
    'packages/util/error/src/index.ts':['HarnessError'],
    [sqliteRoot+'/src/persistence.ts']:['marker','SqliteSessionPersistence'],
  },context);
  const reader=runInNewContext('Object.create(SqliteSessionPersistence.prototype)',context);
  reader.sqlite={path:database};
  return (text,path,id)=>{try { reader.readMarker(text,path,id); } catch(error) { return error.message; }};
}

function reference(adapted,resources){
  const files=resourceEvidence(resources);
  const mod=name=>sqliteRoot+'/src/'+name+'.ts';
  const context={join,Buffer,Uint8Array,constants,zstdCompressSync,zstdDecompressSync,z,HarnessError:Error};
  evaluateDeclarations(adapted,{
    [mod('paths')]:['encodeSegment','projectKey','projectDir','sessionDir'],
    [mod('schema')]:['APPLICATION_ID','SCHEMA_VERSION','TABLES'],
    [mod('sql')]:['SQL_FILES'],
    [mod('codec')]:['event','decodeEnvelope'],
    [mod('row')]:['EVENT_CODEC_JSON','EVENT_CODEC_ZSTD','EVENT_CODEC_UNREADABLE','COMPRESS_MIN_LENGTH','ZSTD_OPTIONS','eventRow','encodeRow','decodeRow'],
    [mod('derivations')]:['usage','assistantMessage','summary','toolCall','toolResult','shadowedRange','shadowed','tokens','builtinDerivations'],
    [mod('derive')]:['IDENTIFIER','REBUILD_CHUNK_EVENTS','registered','trailing','pending','identifier','indexName','objects','DerivedTables'],
    [mod('migrations/frames')]:['UNREADABLE_TYPE','FRAME_CODEC_ZSTD','FRAME_TABLES','segmentV1','frame','orphanFrame','frames'],
    [mod('migrations/cold')]:['V2_TABLES','cold'],
    [mod('migrations/index')]:['MIGRATIONS','prepareSchema'],
  },context);
  const ref=runInNewContext('({names:SQL_FILES,sessionDir,prepareSchema,encodeRow,decodeRow,DerivedTables,builtinDerivations})',context);
  const sql={text:name=>files.get(sqlPrefix+name+'.sql').data.toString('utf8')};
  for(const n of ref.names)assert.ok(sql.text(n).length,n);
  return {...ref,sql};
}

export async function compareSqliteSessions(translated,run){
  const {DatabaseSync}=await import('node:sqlite');
  const ref=reference(translated.adapted,translated.resources);
  const sql=ref.sql.text;
  const temp=fs.mkdtempSync(join(tmpdir(),'dsh-segment-port-'));
  const root=join(temp,'sessions'),segments=join(root,'.segments'),database=join(segments,'sessions.sqlite');
  const home=join(temp,'home'),desktop=join(home,'profiles','desktop');
  const write=(file,value)=>fs.writeFileSync(file,JSON.stringify(value));
  const header=id=>({id,cwd:temp,version:4,createdAt:9,isSeeded:false});
  const event=(seq,label)=>({type:'future/fixture',seq,time:seq-1,data:{label},ignorable:true});
  const a=event(0,'first'),b=event(1,'parent only'),c=event(1,'fork '+'큰'.repeat(1500));
  c.data.nested={'11':false,'2':true,empty:null,quote:'\ud800'};
  let db;
  const open=()=>{db=new DatabaseSync(database);};
  const close=()=>{db?.close();db=undefined;};
  const native=()=>run({home});
  const records=(result,id)=>result[1][id].records.map(r=>r.event);
  const bound=(db,segment,row)=>db.prepare(sql('store/insert-event')).run(segment,row.seq,row.type,row.time,row.surface_op,row.source_seqs,row.ignorable,row.codec,row.data);
  try{
    fs.mkdirSync(segments,{recursive:true});fs.mkdirSync(desktop,{recursive:true});
    write(join(desktop,'package.json'),{dsh:{profile:{bundles:[]}}});
    const projectionServices=['session-projection','agent-preset-registry','agent-loop','session-title','session-query-sqlite']
      .map(id=>({id,name:'@deepseek-ai/dsh-'+id}));
    write(join(desktop,'cordis.patch.yml'),[{insert:[...projectionServices,{id:'seg',name:'@deepseek-ai/dsh-session-persistence-sqlite',config:{root,compression:'zstd',recovery:'report'}}]}]);
    assert.deepEqual(native(),[[],{}]);assert.equal(fs.existsSync(database),false);
    open();db.exec(sql('schema/v1'));
    const oldSegment=db.prepare('INSERT INTO segments VALUES(?,?,?,?)');
    const trace=db.prepare('INSERT INTO traces VALUES(?,?,?,?)');
    const frame=db.prepare('INSERT INTO frames VALUES(?,?,?,?,?)');
    const parent=randomUUID(),fork=randomUUID(),damaged=randomUUID();
    for(const [key,id,base] of [[parent,'parent',0],[fork,'fork',1],[damaged,'damaged',0]]){
      oldSegment.run(key,base?parent:null,base||null,base);
      trace.run(id,JSON.stringify(header(id)),key,0);
    }
    frame.run(parent,0,2,0,Buffer.from([a,b].map(x=>JSON.stringify(x)).join('\n')));
    frame.run(fork,0,1,1,zstdCompressSync(Buffer.from(JSON.stringify(c))));
    frame.run(damaged,0,2,0,Buffer.from(JSON.stringify(a)+'\ninvalid JSON'));
    close();
    const original=join(temp,'original.sqlite');
    fs.copyFileSync(database,original);
    const oracle=new DatabaseSync(original);
    let expected;
    const readStorage=db=>({
      version:db.prepare('PRAGMA user_version').get().user_version,
      events:db.prepare('SELECT seq,type,time,codec,data,ignorable,surface_op,source_seqs FROM events ORDER BY event_no').all().map(row=>
        row.codec===255?{seq:row.seq,unreadable:true}:{codec:row.codec,event:ref.decodeRow(row)}),
      old:db.prepare('SELECT segment_uuid,start_seq,end_seq,codec,hex(payload) AS bytes FROM frames_set_aside ORDER BY segment_uuid,start_seq').all(),
    });
    try{
      oracle.exec('BEGIN IMMEDIATE');
      ref.prepareSchema(oracle,{path:original,sql:ref.sql,compression:'zstd',onStep:()=>{},onSetAside:()=>{}});
      oracle.exec('COMMIT');
      expected=readStorage(oracle);
    }finally{oracle.close();}
    const legacy=id=>{
      const path=ref.sessionDir(root,temp,id);
      fs.mkdirSync(path,{recursive:true});
      const first={type:'session',...header(id),delegationDepth:0};
      const body=[first,event(0,'legacy only')].map(row=>JSON.stringify(row)+'\n').join('');
      fs.writeFileSync(join(path,'session.v4.jsonl.zstd'),zstdCompressSync(Buffer.from(body)));
    };
    legacy('legacy');legacy('fork');
    const upgraded=native();
    assert.deepEqual(upgraded[0],['legacy','damaged','fork','parent']);
    assert.deepEqual(records(upgraded,'legacy'),[event(0,'legacy only')]);
    assert.deepEqual(records(upgraded,'parent'),[a,b]);
    assert.deepEqual(records(upgraded,'fork'),[a,c]);
    assert.ok(upgraded[1].damaged.error);
    open();
    assert.deepEqual(readStorage(db),expected);

    const originalLease=await originalWindowsLease(translated.adapted,temp);
    const archiveDir=database+'.cold';
    fs.mkdirSync(archiveDir);
    const tool={type:'tool/call',seq:1,time:21,data:{name:'fixture',turn:3,step:1,callId:'call-1',arguments:'{}'}};
    const prune={type:'compaction/prune',seq:2,time:22,data:{shadowedTokenCount:10,shadowedRange:{start:0,end:1}}};
    const resultEvent={type:'tool/result',seq:3,time:25,surfaceOp:'append',sourceEventSeqs:[1],data:{
      message:{id:'tool-1',role:'tool',source:{kind:'tool',callId:'call-1'},toolCallId:'call-1',content:[],isError:true},
      error:{code:'fixture-error'}}};
    const settled={type:'assistant/message',seq:4,time:26,surfaceOp:'append',data:{turn:3,step:2,stream:[],
      message:{id:'answer',role:'assistant',source:{kind:'model',provider:'fixture',model:'test'},content:[{type:'text',text:'done'}]},
      usage:{inputTokens:32,outputTokens:7,cacheReadTokens:12}}};
    const title={type:'session/title',seq:5,time:27,data:{title:'복원한 기록'}};
    const payloads=[a,tool,prune,resultEvent,settled,title];
    function archive(id,events,indexed){
      const first=header(id),key=randomUUID();
      const head=Number(db.prepare(sql('store/insert-segment')).run(randomUUID(),null,0).lastInsertRowid);
      db.prepare(sql('store/insert-session')).run(id,JSON.stringify(first),head,0,100);
      for(const row of indexed)bound(db,head,ref.encodeRow(row,'zstd'));
      const bytes=zstdCompressSync(Buffer.from([first,...events].map(v=>JSON.stringify(v)+'\n').join('')));
      const hash=createHash('sha256').update(bytes).digest('hex');
      const file=join(archiveDir,key+'.jsonl.zst');
      fs.writeFileSync(file,bytes);
      assert.equal(db.prepare(sql('cold/record')).run(key,hash,bytes.length,id,head,events.length,100).changes,1);
      assert.equal(db.prepare(sql('cold/evict')).run(head).changes,events.length);
      return {head,file,bytes};
    }
    const damagedArchive=archive('bad archive',payloads,[a,tool,prune,resultEvent,{...settled,time:99},title]);
    const good=archive('archived',payloads,payloads);
    close();
    fs.writeFileSync(good.file,Buffer.concat([good.bytes,Buffer.from([0])]));
    assert.ok(native()[1].archived.error);
    fs.writeFileSync(good.file,good.bytes);
    const artifact=ref.sessionDir(root,temp,'archived');
    const physicalDir=fs.realpathSync(database)+'.session-locks';
    const shared=join(physicalDir,createHash('sha256').update('archived').digest('hex'));
    for(const lock of [artifact,shared]){
      const held=await originalLease.claim(lock);
      try{
        assert.match(native()[1].archived.error,/locked by another opener/);
        if(lock===artifact){const probe=await originalLease.claim(shared);await originalLease.release(probe);}
      }finally{await originalLease.release(held);}
    }
    const warmed=native();
    assert.deepEqual(records(warmed,'archived'),payloads);
    const {registry,definitions}=projectionReference(translated.adapted);
    registry.registrations=new Map(definitions.map(def=>[def.key,{refs:1,def}]));
    for (const [id,events] of [['archived',payloads],['parent',[a,b]],['fork',[a,c]]]) {
      const baseline=registry.restore({},events,0,header(id),0).snapshot;
      assert.deepEqual(warmed[1][id].projections,JSON.parse(JSON.stringify(baseline)));
    }
    assert.match(warmed[1]['bad archive'].error,/Cold Segment is incomplete/);
    assert.equal(fs.existsSync(good.file),false);
    assert.equal(fs.existsSync(damagedArchive.file),true);
    open();
    const codecs=head=>db.prepare('SELECT codec FROM events WHERE segment_id=? ORDER BY seq').all(head).map(r=>r.codec);
    assert.deepEqual(codecs(good.head),payloads.map(e=>ref.encodeRow(e,'zstd').codec));
    assert.deepEqual(codecs(damagedArchive.head),payloads.map(()=>254));
    assert.equal(db.prepare(sql('cold/archive-by-session')).get('archived'),undefined);
    assert.ok(db.prepare(sql('cold/archive-by-session')).get('bad archive'));
    assert.ok(db.prepare('SELECT last_opened_at AS t FROM sessions WHERE session_id=?').get('archived').t>100);
    const derivedRows=(connection,t,head)=>connection.prepare('SELECT * FROM '+t+' WHERE segment_id=? ORDER BY seq').all(head)
      .map(({segment_id,...row})=>row);
    const originalDb=new DatabaseSync(original);
    try{
      originalDb.exec('BEGIN IMMEDIATE');
      const tables=ref.builtinDerivations(ref.sql);
      const derived=new ref.DerivedTables(tables,error=>{throw Error(JSON.stringify(error));},ref.sql);
      derived.install(originalDb,true);
      for(const e of payloads)derived.insert(originalDb,good.head,e.seq,derived.rows(e));
      for(const t of tables){
        assert.ok(derivedRows(originalDb,t.name,good.head).length>0,t.name);
        assert.deepEqual(derivedRows(db,t.name,good.head),derivedRows(originalDb,t.name,good.head));
        assert.deepEqual(derivedRows(db,t.name,damagedArchive.head),[]);
      }
      originalDb.exec('COMMIT');
    }finally{originalDb.close();}
    assert.deepEqual({...db.prepare('SELECT tool,is_error,error_code,duration_ms FROM session_tools WHERE session_id=?').get('archived')},
      {tool:'fixture',is_error:1,error_code:'fixture-error',duration_ms:4});
    close();

    const route=join(segments,createHash('sha256').update('fork').digest('hex')+'.json');
    const marker=markerReference(translated.adapted,database);
    const routeCases=[
      '{',JSON.stringify({id:'fork'}),JSON.stringify({id:42,database}),JSON.stringify({id:'fork',database,extra:true}),
      JSON.stringify({id:'fork',database:database+'.other'}),JSON.stringify({id:'\ud800',database}),
      '{"id":42,"id":"fork","database":'+JSON.stringify(database)+'}',JSON.stringify({id:'fork',database}),
    ];
    for(const text of routeCases) {
      fs.writeFileSync(route,text);
      const expected=marker(text,route,'fork'), actual=native();
      if (expected!==undefined) assert.equal(actual[1].fork.error,expected);
      else assert.deepEqual(records(actual,'fork'),[a,c]);
    }
    const orphan=join(segments,'orphan.json');write(orphan,{});
    assert.match(native().error,/Recorded Segment Session is missing/);fs.unlinkSync(orphan);
    open();db.prepare('UPDATE sessions SET header = ? WHERE session_id = ?').run(JSON.stringify({...header('fork'),version:99}),'fork');close();
    assert.ok(!native()[0].includes('fork'));
    fs.unlinkSync(route);
    fs.renameSync(database,join(temp,'working.sqlite'));
    open();db.exec(sql('schema/v1'));
    db.exec("INSERT INTO segments VALUES('p',NULL,NULL,0); INSERT INTO segments VALUES('f','p',1,2)");
    close();
    assert.match(native().error,/schema version 1/);
    open();assert.equal(db.prepare('PRAGMA user_version').get().user_version,1);
    assert.equal(db.prepare("SELECT count(*) AS n FROM sqlite_schema WHERE name='traces'").get().n,1);
    close();
    return {sqlFiles:ref.names.length,upgrades:[1,2],fork:true,damagedFrames:true,coldArchive:true,coldRestore:true,rollbackPartialRestore:true,sharedAndArtifactOwnership:true,derivedTables:true,routing:true,markerCases:routeCases.length,rollback:true};
  }finally{close();fs.rmSync(temp,{recursive:true,force:true});}
}
