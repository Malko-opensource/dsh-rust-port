import assert from 'node:assert/strict';
import {pinnedCommonJs} from './reference-ts.mjs';
import {pumpSource} from './job-output-pump.mjs';
import {ringSource} from './job-output-ring.mjs';

export async function observeJobOutputPump(manifest) {
  const load=pinnedCommonJs(manifest,new Map());
  const {startPump}=load(pumpSource);
  const {OutputRing}=load(ringSource);
  const sources=[
    {channel:'stdout',reads:[
      {text:'first',nextOffset:5,lossy:false,spillPath:'C:\\Temp\\job-a'},
      {text:'',nextOffset:10,lossy:true},
      {text:'한😀',nextOffset:17,lossy:true,spillPath:'C:\\Temp\\job-b'},
    ]},
    {reads:[
      {text:'',nextOffset:3,lossy:false},
      {text:'\ud800second',nextOffset:12,lossy:false},
      {text:'tail',nextOffset:16,lossy:false},
    ]},
  ];
  const scenarios=[
    {sources,settleAfter:0,reject:false},
    {sources,settleAfter:4,reject:false},
    {sources,settleAfter:4,reject:true},
    {sources:[],settleAfter:0,reject:false},
  ];
  const expected=[];
  for(const scenario of scenarios){
    const ring=new OutputRing();
    const deliveries=[];
    let spills=0;
    const {promise,resolve,reject}=Promise.withResolvers();
    const streams=scenario.sources.map(({channel,reads})=>{
      let ordinal=0,cursor=0;
      return {channel,read(offset){
        assert.equal(offset,cursor);
        const value=reads[ordinal++]??{text:'',nextOffset:offset,lossy:false};
        cursor=value.nextOffset;
        return value;
      }};
    });
    if(scenario.settleAfter===0)resolve();
    const {done}=startPump(streams,{
      spill(index,path){
        deliveries.push({op:'spill',index,path:path??null});
        if(++spills===scenario.settleAfter){
          if(scenario.reject)reject(Error('producer failed'));
          else resolve();
        }
      },
      append(text,options={}){
        ring.append(text,options,16);
        deliveries.push({op:'append',text,options});
      },
    },10,promise);
    assert.equal(spills,streams.length);
    await done;
    expected.push({deliveries,output:ring.readFrom(0)});
  }
  return {scenarios,expected};
}

export async function compareJobOutputPump(manifest, run) {
  const {scenarios,expected}=await observeJobOutputPump(manifest);
  assert.deepEqual(run(scenarios),expected);
  return {scenarios:scenarios.length,deliveries:expected.reduce((n,row)=>n+row.deliveries.length,0)};
}
