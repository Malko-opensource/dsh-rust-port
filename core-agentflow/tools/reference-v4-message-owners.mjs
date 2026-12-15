import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {loadV4Admission} from './reference-v4-system-message.mjs';

export function messageOwnerCases(manifest){
  const native=loadV4Admission(manifest,true);
  const base='packages/session/session-format-v3-to-v4/src/';
  const ctx={...native};
  evaluateDeclarations(manifest.adapted,{[base+'sources.ts']:['mapEventMessages'],[base+'message-sources.ts']:['source','assertV4MessageSources']},ctx);
  const strict=runInNewContext('assertV4MessageSources',ctx),cases=[],expected=[],labels=[];
  const known=new Set(['developer/message']);
  const capture=(fn,row)=>{try{fn(row);return null;}catch(e){return {name:e.name,message:e.message};}};
  function add(label,row,{stored=typeof row?.type==='string',accepted=false,next,raw=JSON.stringify(row)}={}){
    const v=raw===undefined?undefined:JSON.parse(raw);
    const result={developer:capture(native.assertV4DeveloperData,v),source:capture(native.assertV4SourceRowAdmission,v),logical:capture(strict,v)};
    if(stored)result.stored=capture(value=>native.assertV4RowAdmission(value,known),v)?.message??null;
    if(accepted){
      // A malformed committed source is reported at scanner.finish, after
      // every physical hard refusal, even when the later row is recoverable.
      const physical=capture(value=>native.assertV4RowAdmission(value,known),v)||
        (next&&capture(value=>native.assertV4RowAdmission(value,known),next));
      result.accepted=(physical??capture(strict,v))?.message??null;
      assert.ok(result.accepted,'expected a rejected contiguous fixture: '+label);
    }
    labels.push(label);cases.push({raw,stored,accepted,next:JSON.stringify(next)});expected.push(result);
  }
  const msg=(over={})=>({id:'m',role:'user',source:{kind:'user'},content:[{type:'text',text:'x'}],...over});
  const row=(type,data,over={})=>({type,seq:0,time:1,data,...over});
  const addition={type:'tool-addition',toolName:'n'},removal={type:'tool-removal',toolName:'r'};
  const dev=(data={},message={})=>row('developer/message',{turn:1,step:1,message:msg({role:'developer',...message}),...data},{ignorable:true,surfaceOp:'append'});
  for(const v of [undefined,null,false,'hello',[],{},row('unknown',{})])add('other row',v,{stored:false});
  for(const v of [undefined,null,[],1,{}])add('developer data',row('developer/message',v));
  for(const key of ['turn','step'])for(const v of [undefined,null,-1,0,1.5,'1',9007199254740992,1])add('coordinate '+key,dev({[key]:v}));
  for(const v of [undefined,null,[],{},'',false,'\ud800'])add('developer id',dev({},{id:v}));
  for(const value of [undefined,null,[],{},'user',{kind:''},{kind:'plugin'},{kind:'future'},{kind:'\ud800'}]){
    add('developer source',dev({},{source:value}));
    for(const [owner,slot] of [['user/message','self'],['system/message','message'],['assistant/message','message'],['tool/result','message'],
      ['agent/inbox/spliced','inserted'],['session/title-llm-request','messages'],['team/message/queued','message']]){
      const m=msg({source:value}),data=slot==='self'?m:{[slot]:['inserted','messages'].includes(slot)?[m]:m};
      add(owner+' attribution',row(owner,data,{surfaceOp:'append'}));
    }
  }
  for(const block of [null,{}, {type:'other'},addition,removal,{...addition,toolName:''},{...addition,tool:null},{...removal,tool:null}]){
    for(const headerSeq of [undefined,0,-1])add('developer changes',dev({headerSeq},{content:[block]}));
  }
  for(const c of [null,{},[],[null],[{type:'tool-removal'}]]){
    add('ordinary user role',row('user/message',msg({content:c})));
    add('compaction summary',row('compaction/summary',{summary:c}));
    add('compaction rawOutput',row('compaction/summary',{rawOutput:c}));
  }
  for(const owner of ['agent/inbox/spliced','session/title-llm-request']){
    const k=owner==='agent/inbox/spliced'?'inserted':'messages';
    const r=arr=>row(owner,{[k]:arr});
    for(const a of [undefined,null,{},[null],[{}],[msg(),msg({role:'developer'})],[msg({source:{kind:'plugin'}}),msg({role:'developer'})], [msg({source:{kind:'plugin'}}),null]]){
      add('list scan '+owner,r(a));
    }
    add('accepted missing source '+owner,r([msg({source:{}})]),{accepted:true});
    add('accepted malformed list '+owner,r({}),{accepted:true});
    add('accepted malformed element '+owner,r([msg(),null]),{accepted:true});
    add('later hard error wins '+owner,r([msg({source:{}})]),{accepted:true,next:{...dev({turn:0}),seq:8}});
    add('later hard error in second item '+owner,r([msg({source:{kind:'plugin'}}),msg({role:'developer'})]));
    add('good nested opaque '+owner,r([msg({extra:{source:{kind:'plugin'},content:[addition]}})]));
  }
  for(const owner of ['assistant/attempt','assistant/message']){
    for(const chunk of [{type:'block-start',blockType:'tool-addition'},{type:'block-start',blockType:'tool-removal'},
      {type:'block-end',block:addition},{type:'other',block:addition},null]){
      add('stream '+owner,row(owner,{message:msg({role:'assistant'}),stream:[{type:'chunk',chunk}]}));
    }
  }
  add('assistant stream precedes source',row('assistant/message',{message:msg({source:{kind:'plugin'}}),stream:[{type:'chunk',chunk:{type:'block-end',block:removal}}]}));
  for(const v of [undefined,true,false,null,'true',{}])add('schema declaration',row('request/header',{header:{tools:[null,{name:'x',deferLoading:v,parameters:{deferLoading:false}}]}}));
  add('defer before retired header',row('request/header',{header:{system:'old',tools:[{deferLoading:false}]}}));
  for(const n of ['-0','1e400']){const r=dev();add('number '+n,r,{raw:JSON.stringify(r).replace('"turn":1','"turn":'+n)});}
  return {cases,labels,expected};
}
export function compareMessageOwners(manifest,run){
  const {cases,labels,expected}=messageOwnerCases(manifest),actual=run(cases);
  assert.equal(actual.length,cases.length);
  actual.forEach((value,i)=>assert.deepEqual(value,expected[i],labels[i]+' '+cases[i].raw));
  return {cases:cases.length,afterGap:cases.filter(c=>c.stored).length,accepted:cases.filter(c=>c.accepted).length};
}
