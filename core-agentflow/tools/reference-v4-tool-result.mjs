import assert from 'node:assert/strict';
import {loadV4Admission} from './reference-v4-system-message.mjs';

export function toolResultCases(manifest){
  const original=loadV4Admission(manifest,true),cases=[],labels=[];
  const add=(label,row,stored=row?.type==='tool/result')=>{labels.push(label);cases.push({raw:JSON.stringify(row),stored});};
  const valid=(call='a',seq=5)=>({
    type:'tool/result',seq,time:1,surfaceOp:'append',
    data:{error:{name:'ToolNotStartedError',code:'TOOL_NOT_STARTED'},
      message:{id:'forked-tool-result-'+call+'-'+seq,source:{kind:'tool',callId:call},role:'tool',
        toolCallId:call,isError:true,content:[{type:'text',text:''}]}},
  });
  function change(label,fn){const row=valid();fn(row,row.data,row.data.message);add(label,row);}
  for(const value of [undefined,null,[],{},1,'tool/result',{type:'other',data:null}])add('non-result',value);
  add('append',valid());add('lone-surrogate call',valid('\ud800'));add('unicode/hyphen call',valid('🌷-a-0'));
  for(const seq of [0,Number.MAX_SAFE_INTEGER,Number.MAX_SAFE_INTEGER+1])add('numeric bound '+seq,valid('a',seq));
  change('replacement',(r,d,m)=>{r.surfaceOp={op:'replace',startSeq:1,endSeq:3};r.sourceEventSeqs=[3];m.id='forked-tool-result-a-3';});
  for(const value of [null,undefined,[],true])change('data '+value,r=>{r.data=value;});
  for(const key of ['id','role','toolCallId','source','isError','content']){
    for(const val of [null,undefined,'',false,{}])change(key+' '+String(val),(r,d,m)=>{m[key]=val;});
  }
  for(const val of [null,{},1,{name:'stale',code:'different'}])change('different error code',(r,d)=>{d.error=val;});
  for(const val of [undefined,null,'a','',[],{toString:null},[{},[null]]])change('source call id',(r,d,m)=>{m.source.callId=val;});
  for(const suffix of ['', '0','05','5.0','+5','-1','5e0','5\n',' 5','５','9007199254740992','9'.repeat(140)])
    change('suffix '+suffix,(r,d,m)=>{m.id='forked-tool-result-a-'+suffix;});
  for(const op of [null,undefined,{},'replace',{op:'replace'}])change('unmatched operation',r=>{r.surfaceOp=op;});
  for(const refs of [null,undefined,[],[4],['4'],[4,4],[6],{start:4,end:4}]){
    change('replacement references',(r,d,m)=>{m.id='forked-tool-result-a-4';r.surfaceOp={op:'replace'};r.sourceEventSeqs=refs;});
    change('append references',r=>{r.sourceEventSeqs=refs;});
  }
  for(const val of [[],[null],[{}],[{type:'text',text:false}],[{type:'text',text:'\udfff'}],
    [{type:'tool-result'}],[{type:'tool-addition'}],[{type:'x',opaque:{type:'tool-result'}}]]){
    change('content',(r,d,m)=>{m.content=val;});
  }
  change('mismatched source kind',(r,d,m)=>{m.source.kind='other';});
  change('retired attribution precedes native fields',(r,d,m)=>{m.id='';m.source.kind='plugin';});
  change('role precedes attribution',(r,d,m)=>{m.role='developer';m.source.kind='plugin';});
  change('ordinary block precedes attribution',(r,d,m)=>{m.source.kind='plugin';m.content=[{type:'tool-removal'}];});
  change('ordinary fork prefix',(r,d,m)=>{m.id='forked-tool-results-a-5';d.error.name='Other';});
  change('wrong name',(r,d)=>{d.error.name='Other';});
  change('empty call accepted by fork owner only',(r,d,m)=>{m.id='forked-tool-result--5';m.source.callId='';m.toolCallId='';});
  change('ordinary result may omit error flag',(r,d,m)=>{delete d.error;delete m.isError;});
  change('null error still present',(r,d,m)=>{d.error=null;m.isError=false;});
  change('unknown envelope key with invalid result',(r,d,m)=>{r['\ud800']=1;m.id='';});
  change('legal opaque message key',(r,d,m)=>{m['\ud800']={opaque:'x'};});
  for(const seq of [undefined,null,'5',true,{},[],[null,[{},1]],{toString:'x'},[{toString:null}]])
    change('sequence display',(r,d)=>{r.seq=seq;d.message={};});
  for(const numeric of ['-0','1e400','1e-7','1e21','9007199254740993']){
    const r=valid();r.data.message={};labels.push('sequence '+numeric);
    cases.push({raw:JSON.stringify(r).replace('"seq":5','"seq":'+numeric),stored:true});
  }
  // A typed NativeError can retain the original diagnostic code units. Legacy
  // store error strings use UTF-8 and cannot expose lone surrogates in a message.
  const lone=valid();lone.seq='\ud800';lone.data.message={};add('lossless direct diagnostic',lone,false);
  const capture=(fn,value)=>{try{fn(value);return null;}catch(e){return {name:e.name,message:e.message};}};
  const expected=cases.map(({raw,stored})=>{
    const row=raw===undefined?undefined:JSON.parse(raw);
    const result={message:capture(original.assertV4ToolResultMessage,row),fork:capture(original.assertV4ForkResult,row)};
    if(stored)result.stored=capture(original.assertV4RowAdmission,row)?.message??null;
    return result;
  });
  return {cases,labels,expected};
}
export function compareToolResults(manifest,run){
  const {cases,labels,expected}=toolResultCases(manifest),actual=run(cases);
  assert.equal(actual.length,expected.length);
  actual.forEach((v,i)=>assert.deepEqual(v,expected[i],labels[i]+' '+cases[i].raw));
  return {cases:cases.length,stored:cases.filter(c=>c.stored).length};
}
