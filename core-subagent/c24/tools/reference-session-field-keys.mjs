import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {loadV4Admission} from './reference-v4-system-message.mjs';

const base='packages/session/session-format-v3-to-v4/src/';
export function sessionFieldKeyCases(manifest){
  const bindings=loadV4Admission(manifest,true),sources=[...manifest.adapted,...manifest.errorModules];
  function load(path,names){
    const ctx={...bindings};
    evaluateDeclarations(sources,{[path]:names},ctx);
    for(const name of names)bindings[name]=runInNewContext(name,ctx);
  }
  load('packages/session/session-format/src/json.ts',['sessionFormatSafeInteger']);
  load('packages/session/session-format-v1-to-v2/src/codec.ts',['EVENT_REQUIRED','EVENT_OPTIONAL','EVENT_KEYS','jsonRecord','decodeSeqRanges','decodeEvent']);
  load(base+'sources.ts',['mapEventMessages','RENAMED_PRODUCERS','RELEASED_SAME_NAME_PRODUCERS','producerKind','rewritePluginSource','rewriteV3MessageSource']);
  load(base+'tool-role.ts',['WRAPPER_FIELDS','MESSAGE_FIELDS','extensionFields','resultContent','liftToolResult']);
  load(base+'content.ts',['V3_BLOCK_TYPES','migrateBlock','migrateV3Content','migrateMessage','migrateChunk','migrateV3EventContent']);
  load(base+'facts.ts',['childCatalogSource']);
  load(base+'validation.ts',['validateDeliveryAccepted']);
  load(base+'extension-identities.ts',['RELEASED_V3_EVENT_TYPES','namespaceV3OpaqueEvent']);
  load(base+'references.ts',['object','remapV3References']);
  load(base+'migration.ts',['ReleasedV3ToV4Stage']);
  const cases=[],labels=[],expected=[];
  const extensions=Object.fromEntries([
    ['z',1],['\ud800','first'],['\udfff','second'],['\ufffd','replacement'],['\u0000','nul'],
    ['a\ud800b','embedded'],['🌷','non-BMP'],['__proto__',{x:1}],['constructor','own'],
    ['10',10],['2',2],['01',1],['4294967294','index'],['4294967295','ordinary'],
  ]);
  const raw=value=>JSON.stringify(value);
  const event=(type,data,more={})=>({type,time:1,seq:0,data,surfaceOp:'append',...more});
  const text={type:'text',text:'hello'};
  const user=()=>event('user/message',{id:'u',role:'user',source:{kind:'user'},content:[{...text}]});
  const tool=()=>event('tool/result',{message:{id:'r',role:'tool',source:{kind:'tool',callId:'c'},toolCallId:'c',content:[{...text}]}});
  const system=()=>event('system/message',{turn:1,step:1,message:{id:'s',role:'system',source:{kind:'system-prompt'},content:[{...text}]}});
  const wrapper=()=>event('tool/result',{message:{id:'r',role:'user',source:{kind:'tool',callId:'c'},content:[{type:'tool-result',toolCallId:'c',content:[{...text}]}]}});
  function append(kind,label,source,reject=false){
    const row=JSON.parse(source);
    let value;
    if(kind==='lift'){
      const stage=new bindings.ReleasedV3ToV4Stage({sourceHeader:{version:3,id:'v4-admission',createdAt:1,isSeeded:false,delegationDepth:0,cwd:'C:\\fixture'},sourceInheritedEventCount:0},[]);
      const rows=[],context={emitEvent:event=>rows.push(event)};
      stage.transformEvent(row,context);
      stage.finish(context);
      value=raw(rows);
    }else{
      bindings.assertV4RowAdmission(row);
      if(reject){assert.throws(()=>bindings.decodeEvent(row,1),/unexpected field/);value=raw([]);}
      else value=raw([bindings.decodeEvent(row,1)]);
    }
    labels.push(label);cases.push({kind,raw:source,reject});expected.push(value);
  }
  for(const [name,maker] of [['user',user],['tool',tool],['system',system]]){
    for(const location of ['data','message','source','block']){
      const row=maker(),m=name==='user'?row.data:row.data.message;
      const target=({data:row.data,message:m,source:m.source,block:m.content[0]})[location];
      Object.defineProperties(target,Object.getOwnPropertyDescriptors(extensions));
      for(const kind of ['plain','zstd'])append(kind,name+' '+location+' '+kind,raw(row));
    }
    const row=maker();row['\ud800']='closed envelope';append('plain',name+' unknown envelope field',raw(row),true);
  }
  const dup=user();dup.data['\ud800']=2;
  const duplicate=raw(dup).replace('"\\ud800":2','"\\ud800":1,"\\ud800":2');
  append('plain','repeated key retains the last value',duplicate);
  const opaque=event('fixture/unknown',{...extensions,content:{...extensions}},{ignorable:true});
  delete opaque.surfaceOp;append('plain','unknown extension payload',raw(opaque));
  for(const slot of ['message','result','data','source','block','both']){
    const row=wrapper(),msg=row.data.message,result=msg.content[0],block=result.content[0];
    const places=slot==='both'?[msg,result]:[({message:msg,result,data:row.data,source:msg.source,block})[slot]];
    for(const place of places)Object.defineProperties(place,Object.getOwnPropertyDescriptors(extensions));
    append('lift','V3 '+slot,raw(row));
  }
  const dupLift=wrapper();
  dupLift.data.message['\ud800']=2;
  append('lift','duplicate extension key before owner prefix',raw(dupLift).replace('"\\ud800":2','"\\ud800":"old","\\ud800":2'));
  const colliding=wrapper();colliding.data.message['plugin:result:\ud800']='outer';colliding.data.message.content[0]['\ud800']='inner';
  append('lift','nested owner prefix collision',raw(colliding));
  const rewritten=user();rewritten.data.source={kind:'plugin',plugin:'other','\udfff':{...extensions}};
  rewritten.data.content=[{type:'plugin-specific','\ud800':false}];append('lift','rewritten producer and content',raw(rewritten));
  return {cases,labels,expected};
}
export function compareSessionFieldKeys(manifest,run){
  const {cases,labels,expected}=sessionFieldKeyCases(manifest),actual=run(cases);
  assert.equal(actual.length,cases.length);
  actual.forEach((value,i)=>{
    // The transport returns original JSON text. Parsing applies the same
    // duplicate and integer-key enumeration rules as the released JS caller.
    assert.equal(JSON.stringify(JSON.parse(value)),expected[i],labels[i]);
  });
  return Object.fromEntries(['plain','zstd','lift'].map(kind=>[kind,cases.filter(c=>c.kind===kind).length]));
}
