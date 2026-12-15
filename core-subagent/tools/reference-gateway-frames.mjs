import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {protocolPath} from './gateway-protocol.mjs';

export function compareGatewayFrames(adapted,run) {
  function numericBits(value) {
    if (typeof value==='number') {
      const bytes=Buffer.alloc(8);
      bytes.writeDoubleBE(value);
      return [bytes.toString('hex')];
    }
    return value!==null && typeof value==='object' ? Object.values(value).flatMap(numericBits) : [];
  }
  const realm={numericBits};
  evaluateDeclarations(adapted,{
    'packages/util/values/src/index.ts':['hasIntrinsicConstructor','isIntrinsicObjectPrototype','hasPlainArrayPrototype','hasPlainObjectPrototype','hasPlainPrototype'],
    'packages/typert/protocol/src/json-value.ts':['visitJsonValue','isRemoteJsonValue'],
    [protocolPath]:['parseMessage','exactKeys','validId','isRecord','parseRemoteStreamClientMessage','parseRemoteStreamServerMessage'],
  },realm);
  const reference=runInNewContext('(client,text)=>{try {const read=client?parseRemoteStreamClientMessage:parseRemoteStreamServerMessage;'+
    'const value=read(text); return {value:JSON.stringify(value),numbers:numericBits(value)};} catch(e){return {error:e.message,syntax:e.cause instanceof SyntaxError};}}',realm);
  const texts=['','null','[1]','false','{','{}','{"type":"end","streamId":"\\ud800"}',
    '{"type":"item","streamId":"s","value":[[{"x":-0}]]}','{"type":"item","streamId":"s","value":1e400}',
    '{"type":"open","streamId":"s","endpoint":"x","payload":[-0,1e400]}',
    '{"type":"item","streamId":"first","streamId":"last","value":null}'];
  for (const type of ['open','end','item','error','cancel','unknown']) {
    const item={type,streamId:'one'};
    for (const extra of [{},{endpoint:'name',payload:null},{endpoint:'',payload:{}},{payload:{}},{value:null},
      {value:[]},{value:{a:[1,true]}},{extra:false},{error:{code:'',message:'x',details:{}}},
      {error:{code:'bad',message:'m',details:null}},{error:{code:'x',message:'m',details:[],more:1}}]) {
      texts.push(JSON.stringify({...item,...extra}));
    }
    for (const id of [null,0,'',{},['id']]) texts.push(JSON.stringify({type,streamId:id}));
  }
  const inputs=texts.flatMap(text=>[true,false].map(from_client=>({from_client,text})));
  const actual=run(inputs);
  assert.equal(actual.length,inputs.length);
  inputs.forEach(({from_client,text},i)=>{
    const expected=JSON.parse(JSON.stringify(reference(from_client,text)));
    if ('value' in expected) {
      assert.equal(typeof actual[i].value,'string','expected accepted frame '+i);
      const value=JSON.parse(JSON.stringify(JSON.parse(actual[i].value)));
      assert.deepEqual(value,JSON.parse(expected.value),'frame '+i);
      assert.deepEqual(actual[i].numbers,expected.numbers,'numeric representation '+i);
    } else assert.deepEqual(actual[i],expected,'rejection '+i);
  });
  return {frames:inputs.length};
}

