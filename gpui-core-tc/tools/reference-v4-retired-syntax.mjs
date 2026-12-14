import assert from 'node:assert/strict';
import {loadV4Admission} from './reference-v4-system-message.mjs';

export function retiredSyntaxCases(manifest){
  const api=loadV4Admission(manifest,true),cases=[],labels=[],expected=[];
  const known=new Set(['developer/message']);
  function capture(fn,row){
    try{fn(row);return null;}catch(error){return {name:error.name,message:error.message};}
  }
  function add(label,row,{stored=!!row&&typeof row==='object'&&!Array.isArray(row),raw=JSON.stringify(row)}={}){
    const input=raw===undefined?undefined:JSON.parse(raw);
    const direct=capture(api.assertV4RetiredSyntax,input),out={direct};
    if(stored){
      const refused=capture(v=>api.assertV4RowAdmission(v,known),input);
      if(refused&&!refused.message.isWellFormed()){
        // The existing storage error ABI is Rust String. Keep the exact original
        // non-scalar diagnostic on the lossless native validator face.
        stored=false;
      }else out.stored=refused?.message??null;
    }
    cases.push({raw,stored});labels.push(label);expected.push(out);
  }
  const message={id:'m',role:'user',source:{kind:'future-owner'},content:[{type:'text',text:'ok'}]};
  const wrap={type:'tool-result'};
  const row=(type,data,seq=2,more={})=>({type,data,seq,time:1,...more});
  for(const v of [undefined,null,[],false,23,'x'])add('non-record',v);
  for(const name of ['tool/code-dispatch-start','tool/code-dispatch'])for(const flag of [undefined,null,false,0,true,'true']){
    add('retired type and exact ignorable',row(name,{ignored:wrap},[],{ignorable:flag}));
  }
  for(const v of [undefined,null,false,[],{}, {header:null},{header:[]},{header:{}},{header:{system:null}},{header:{system:false,tools:[{deferLoading:false}]}},
    {header:{parameters:{system:wrap},tools:[{name:'opaque',parameters:{type:'object',content:[wrap]}}]}}]){
    add('request header before sequence',row('request/header',v,{toString:null}));
  }
  const owners=[
    ['user/message',m=>m],['developer/message',m=>({turn:1,step:1,message:{...m,role:'developer'}})],
    ['assistant/message',m=>({message:m})],['team/message/queued',m=>({message:m})],['tool/ptc-dispatch',m=>m],
    ['agent/inbox/spliced',m=>({inserted:[null,[],m]})],['session/title-llm-request',m=>({messages:[m]})],
  ];
  for(const [name,payload] of owners){
    for(const v of [[wrap],[null,{type:'text',extension:wrap},wrap],{},null,[],[{type:'other',content:[wrap]}],['tool-result']]){
      add(name+' content',row(name,payload({...message,content:v})));
    }
    add('opaque nested replay '+name,row(name,{...payload({...message,content:[]}),extra:{message:{content:[wrap]},stream:[wrap]}}));
  }
  for(const owner of ['assistant/attempt','assistant/message','extension/unknown']){
    for(const chunk of [null,{}, {type:'block-start',blockType:'tool-result'},{type:'block-end',block:wrap},
      {type:'block-start',block:wrap},{type:'block-end',blockType:'tool-result'},{type:'other',block:wrap}]){
      add(owner+' stream',row(owner,{message,stream:[null,{type:'other',chunk:{type:'block-end',block:wrap}},{type:'chunk',chunk}]}));
    }
  }
  for(const key of ['summary','rawOutput','extension']){
    for(const block of [wrap,null,{type:'other',content:[wrap]}])add('compaction '+key,row('compaction/summary',{[key]:[null,block]}));
  }
  for(const type of [null,[],[{}],{},{toString:null},[{toString:17}],'turn/start','extension/unknown']){
    for(const seq of [null,[],{toString:false},[{},[{toString:null}]]]){
      add('opaque diagnostic eager type then seq',row(type,{nested:{content:[wrap]}},seq));
      add('primitive data skips invalid coercion',row(type,[],seq));
    }
  }
  for(const seq of [undefined,null,true,false,'\ud800','x\udfffy',[],[null,true,['x',null,{}]],{}, {valueOf:0},{toString:0},[1,[{toString:0}]]]){
    const item=row('user/message',{...message,content:[wrap]});item.seq=seq;add('original String(seq) output',item);
  }
  for(const number of ['-0','1e400','-1e400','1e-7','1e-6','1e20','1e21','9007199254740993']){
    const r=row('tool/ptc-dispatch',{content:[wrap]},25);
    add('binary64 sequence '+number,r,{raw:JSON.stringify(r).replace('"seq":25','"seq":'+number)});
  }
  add('developer role refusal precedes retired content',row('user/message',{...message,role:'developer',content:[wrap]}));
  add('retired producer refusal precedes retired content',row('user/message',{...message,source:{kind:'plugin'},content:[wrap]}));
  add('ordinary controls precede eager coercion',row('assistant/attempt',{stream:[{type:'chunk',chunk:{type:'block-start',blockType:'tool-removal'}}]},{toString:0}));
  add('system message owns its content',row('system/message',{turn:1,step:1,message:{...message,role:'system',content:[wrap]}}));
  add('tool result owns its content',row('tool/result',{message:{...message,role:'tool',content:[wrap]}}));
  return {cases,labels,expected};
}
export function compareRetiredSyntax(manifest,run){
  const {cases,labels,expected}=retiredSyntaxCases(manifest),actual=run(cases);
  assert.equal(actual.length,cases.length);
  actual.forEach((v,i)=>assert.deepEqual(v,expected[i],labels[i]+' '+cases[i].raw));
  return {cases:cases.length,afterGap:cases.filter(c=>c.stored).length};
}
