import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {openPackaged} from '../app/src/host-stream-iterator.js';
import {liveToolContract,liveToolSource,liveToolTarget} from './live-tool-results.mjs';
import {referenceBytes} from './reference-values.mjs';

const root=new URL('../',import.meta.url);
const manifest=JSON.parse(readFileSync(new URL('upstream/translated.json',root)));
const source=[...manifest.adapted,...manifest.pluginConfigs].find(row=>row.path===liveToolSource);

test('regenerates the live tool stream name and checks result and disposal order',()=>{
  const raw=referenceBytes(source);
  assert.equal(liveToolContract(raw),readFileSync(new URL(liveToolTarget,root),'utf8'));
  const change=raw.toString().replace('if (result.isError ||','if (!result.isError ||');
  assert.notEqual(change,raw.toString());
  assert.throws(()=>liveToolContract(change),/result.isError/);
});

test('the packaged bridge encodes a scoped result request and closes its original stream',async()=>{
  const calls=[];
  const send=async (name,value)=>{
    calls.push([name,value]);
    if (name.endsWith('_open')) return 'result-stream';
    if (name.endsWith('_next')) return '{"available":true,"value":null}';
  };
  const endpoint='toolResults/watch';
  const stream=openPackaged(send,endpoint,{args:{request:{sessionId:'\ud800-session',seq:0}}});
  assert.deepEqual(await stream.next(),{value:{available:true,value:null},done:false});
  await stream.return();
  assert.deepEqual(calls,[
    ['host_stream_open',{endpoint,payload:'{"args":{"request":{"sessionId":"\\ud800-session","seq":0}}}'}],
    ['host_stream_next',{streamId:'result-stream'}],
    ['host_stream_close',{streamId:'result-stream'}],
  ]);
  calls.length=0;
  const request={get sessionId(){assert.fail('unexpected getter');},seq:7};
  const invalid=openPackaged(send,endpoint,{args:{request}});
  await invalid.next();
  await invalid.return();
  assert.deepEqual(JSON.parse(calls[0][1].payload),{args:{request:null}});
});
