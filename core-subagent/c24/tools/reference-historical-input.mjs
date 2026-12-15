import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import {scheduler} from 'node:timers/promises';
import {constants,zstdCompressSync,zstdDecompressSync} from 'node:zlib';
import {historicalInputSource} from './historical-generation-input.mjs';
import {evaluateDeclarations} from './reference-declarations.mjs';

export async function historicalInputCases(manifest) {
  const root=historicalInputSource.slice(0,historicalInputSource.lastIndexOf('/')+1);
  const ctx={Buffer,constants,performance,scheduler,zstdDecompressSync,
    zstdDecompressAsync:async(...args)=>zstdDecompressSync(...args),NodePrivateZstdFrameDecoder:{create:()=>undefined}};
  evaluateDeclarations([...manifest.adapted,...manifest.nativePathInputs],{
    [root+'zstd-public-decoder.ts']:['PublicZstdFrameDecoder'],
    [root+'zstd.ts']:['ZSTD_MAGIC','scanZstdFrames','INCOMPLETE_FRAME_OPTIONS','decompressZstdPrefix','createZstdFrameDecoder'],
    [historicalInputSource]:['MIGRATION_WORK_CHUNK_BYTES','MIGRATION_DECODE_YIELD_INTERVAL_MS','asError','storedVersion',
      'parseJson','MigratingJsonlRows','startMigrationStream','consumeMigrationBytes','decodeStreamingMigration','assertIndependentHeaderFrame'],
  },ctx);
  const decode=runInNewContext('decodeStreamingMigration',ctx);
  // The native path reads through the installed catalog. These accepted payloads
  // survive every adjacent migration used by the sample.
  const format={createRestore(){const data=[];return {decodeRow:row=>data.push(row.data),finish:()=>data};}};
  const plain=(version=3)=>Buffer.from(JSON.stringify({type:'session',version,id:'fixture',createdAt:1,
    cwd:'C:\\fixture',delegationDepth:0,...(version>=2?{isSeeded:false}:{})})+'\n');
  const frame=input=>zstdCompressSync(input,{params:{[constants.ZSTD_c_checksumFlag]:1}});
  const close=Buffer.from('{"type":"turn/end"}\n');
  const row=Buffer.from(JSON.stringify({type:'custom',seq:0,time:1,ignorable:true,data:{text:'가😀'}})+'\n');
  const split=row.indexOf(Buffer.from('😀'))+1;
  const inputs=[],labels=[];
  function add(label,version,encoding,...parts){inputs.push({version,encoding,bytes:Buffer.concat(parts).toString('base64')});labels.push(label);}
  for(const v of [0,1,2,3]){
    const h=plain(v);
    add('empty historical log',v,'none',h);
    add('empty compressed historical log',v,'zstd',frame(h));
    add('ignored partial plain record',v,'none',h,Buffer.from('{oops'));
    add('deferred syntax at turn boundary',v,'none',h,Buffer.from('!\n'),close);
    add('deferred syntax without close',v,'zstd',frame(h),frame(Buffer.from('!\n')));
  }
  const h=plain(3), zipped=frame(h);
  const pieces=[frame(row.subarray(0,split)),frame(Buffer.alloc(0)),frame(row.subarray(split))];
  add('plain complete row',3,'none',h,row);
  // Split one scalar exactly at the parser's work boundary inside one verified frame.
  add('work chunk splits a UTF-8 scalar',3,'zstd',zipped,
    frame(Buffer.concat([Buffer.alloc(1024*1024-split,0x20),row])));
  add('replacement decoding of invalid UTF-8',3,'zstd',zipped,
    frame(Buffer.concat([row.subarray(0,split-1),Buffer.from([0xff]),row.subarray(split+3)])));
  add('UTF-8 code point and record split across frames',3,'zstd',zipped,...pieces);
  add('earliest syntax error, then duplicate discriminator',3,'none',h,row,Buffer.from('!\n?\n{"type":3,"type":"turn/end"}\n'));
  add('first parsed record after syntax is not a commit',3,'none',h,Buffer.from('!\nnull\n[]\n{}\n{"type":"else"}\n'));
  add('allow complete rows from a torn final frame',3,'zstd',zipped,frame(row).subarray(0,-1));
  add('refuse an unfinished record in complete frames before torn suffix',3,'zstd',zipped,pieces[0],pieces[2].subarray(0,-1));
  add('complete frame checksum before any of its rows',3,'zstd',zipped,(()=>{const f=frame(Buffer.concat([Buffer.from('!\n'),close]));f[f.length-1]^=1;return f;})());
  add('frame with extra header line',3,'zstd',frame(Buffer.concat([h,Buffer.from('\n')])));
  add('empty header frame',3,'zstd',frame(Buffer.alloc(0)));
  for(const header of ['[]\n','null\n','{"version":-0}\n','{"version":4}\n','!\n','']){
    add('header '+JSON.stringify(header),3,'none',Buffer.from(header));
  }
  add('empty compressed source',3,'zstd',Buffer.alloc(0));
  const expected=[];
  for(const sample of inputs){
    try{expected.push({data:await decode(Buffer.from(sample.bytes,'base64'),sample.encoding,sample.version,format)});}
    catch(error){expected.push({error:error.message});}
  }
  return {inputs,labels,expected:JSON.parse(JSON.stringify(expected))};
}

export async function compareHistoricalInput(manifest,run) {
  const {inputs,labels,expected}=await historicalInputCases(manifest);
  const actual=run(inputs);
  assert.equal(actual.length,expected.length);
  for(let i=0;i<expected.length;i++)assert.deepEqual(actual[i],expected[i],labels[i]+' v'+inputs[i].version);
  return {cases:inputs.length,errors:expected.filter(r=>r.error).length,versions:[...new Set(inputs.map(r=>r.version))]};
}
