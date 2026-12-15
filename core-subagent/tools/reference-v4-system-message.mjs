import assert from 'node:assert/strict';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {runInNewContext} from 'node:vm';
import {systemMessageSource} from './v4-system-message.mjs';
const base=systemMessageSource.slice(0,systemMessageSource.lastIndexOf('/')+1);

export function loadV4Admission(manifest,toolResults=false){
  const sources=[...manifest.adapted,...manifest.errorModules],exports={};
  function load(path,selected,exposed=selected){
    const ctx={...exports};evaluateDeclarations(sources,{[path]:selected},ctx);
    for(const name of exposed)exports[name]=runInNewContext(name,ctx);
  }
  load('packages/session/session-format/src/error.ts',['SessionFormatError','SessionFormatUnsupportedMigrationError']);
  load('packages/session/session-format/src/json.ts',['isSessionFormatJsonObject','sessionFormatCount']);
  load(base+'developer.ts',['assertToolChange','assertContent','assertDeveloperMessage','assertOrdinaryMessage','assertV4DeveloperData'],['assertV4DeveloperData']);
  load(base+'message-sources.ts',['source','assertV4SourceRowAdmission'],['assertV4SourceRowAdmission']);
  load(base+'retired-syntax.ts',['assertBlock','assertContent','assertMessageContent','assertV4RetiredSyntax'],['assertV4RetiredSyntax']);
  load(systemMessageSource,['record','string','positive','image','assertV4SystemMessageFields'],['assertV4SystemMessageFields']);
  if(toolResults){
    load(base+'tool-role.ts',['assertV4ToolResultMessage']);
    load(base+'fork-result.ts',['assertV4ForkResult']);
  }
  load(base+'codec.ts',['assertV4RowAdmission']);
  return exports;
}

export function systemMessageCases(manifest){
  const exports=loadV4Admission(manifest);
  const cases=[],labels=[];
  const add=(name,row)=>{labels.push(name);cases.push({raw:JSON.stringify(row),stored:row?.type==='system/message'});};
  for(const value of [undefined,null,[],true,{},'system/message',{type:'user/message',data:false}])add('non-system',value);
  const text={type:'text',text:'hello'},attachment={attachmentId:'a',mediaType:'image/png',bytes:1,width:1,height:1};
  const message=(change={})=>({id:'id',role:'system',content:[text],source:{kind:'system-prompt'},...change});
  const row=(data,extra={})=>({type:'system/message',seq:1,time:1,data,...extra});
  const block=(value)=>row({turn:1,step:1,message:message({content:[value]})});
  const img=fields=>block({type:'image',attachment:fields});
  for(const value of [undefined,null,[],0,'x'])add('bad data',row(value));
  for(const key of ['turn','step'])for(const value of [0,-1,2.5,'1',null,undefined,9007199254740992]){
    add('bad '+key,row({turn:1,step:1,message:message(),[key]:value}));
  }
  for(const m of [null,[],{},message({id:''}),message({id:'\ud800'}),message({role:'user'}),
    message({role:'developer'}),message({content:{}}),message({content:[]})]){
    add('message fields',row({turn:1,step:2,message:m}));
  }
  for(const value of [null,{}, {type:''},{type:'x',data:{nested:'opaque'}},text,{type:'text',text:false},
    {type:'reasoning',text:'\ud800'},{type:'tool-result'},{type:'tool-call',name:'x',arguments:''},
    {type:'tool-call',id:'i',name:'',arguments:''},{type:'tool-call',id:'i',name:'x',arguments:[]},
    {type:'tool-call',id:'i',name:'x',arguments:'{}'}, {type:'tool-removal'}, {type:'tool-addition'}])add('content block',block(value));
  for(const mediaType of ['image/png','image/jpeg','image/webp','image/gif','image/jpg',null])add('image media',img({...attachment,mediaType}));
  for(const [key,value] of [['width',0],['height',-1],['bytes',2.5],['bytes',0],['name',null],['name',''],
    ['attachmentId',''],['originalDimensions',null],['originalDimensions',{width:1}],['originalDimensions',{width:1,height:2}]]){
    add('image '+key,img({...attachment,[key]:value,extra:{opaque:true}}));
  }
  add('errors in different owners',row({turn:0,step:0,message:message({role:'developer',source:{kind:'plugin'}})}));
  add('retired producer before fields',row({turn:0,step:0,message:message({source:{kind:'plugin'}})}));
  add('role owns first block error',row({turn:0,step:0,message:message({content:[{type:'tool-addition'}],source:{kind:'plugin'}})}));
  add('abrupt seq coercion',row({turn:0,step:0,message:message()},{seq:[{toString:null}]}));
  for(const value of ['-0','1e400','9007199254740991']){
    const r=row({turn:1,step:1,message:message()});cases.push({raw:JSON.stringify(r).replace('"turn":1','"turn":'+value),stored:true});labels.push('binary64 '+value);
  }
  const expected=cases.map(({raw,stored})=>{
    const value=raw===undefined?undefined:JSON.parse(raw),result={direct:null};
    try{exports.assertV4SystemMessageFields(value);}catch(e){if(e.name!=='SessionFormatError')throw e;result.direct={name:e.name,message:e.message};}
    if(stored){try{exports.assertV4RowAdmission(value);result.stored=null;}catch(e){result.stored=e.message;}}
    return result;
  });
  return {cases,labels,expected};
}
export function compareSystemMessageFields(manifest,run){
  const {cases,labels,expected}=systemMessageCases(manifest),actual=run(cases);
  assert.equal(actual.length,expected.length);
  actual.forEach((value,i)=>assert.deepEqual(value,expected[i],labels[i]+' '+cases[i].raw));
  return {direct:cases.length,stored:cases.filter(c=>c.stored).length};
}
