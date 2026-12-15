import assert from 'node:assert/strict';
import { projectionReference } from './reference-projection-views.mjs';

export function compareProjectionFolds(adapted, runNative) {
  const {registry, definitions} = projectionReference(adapted);
  const model = {provider:'local',model:'model',reasoningEffort:'high'};
  const request = (selection, defaulted) => ({header:{
    config:selection, ...(defaulted ? {adapterDefaults:{reasoningEffort:true}} : {})
  }});
  const actions = [
    ['session/title',{title:'초기 제목'}],
    ['agent-preset/selected',{agentPreset:'review'}],
    ['user/message',{source:{kind:'context'},content:[]}],
    ['user/message',{source:{kind:'user'},content:[{type:'text',text:'hello'}]}],
    ['turn/start',{turn:1}],
    ['model/selection',model],
    ['model/selection',{...model}],
    ['request/header',request(model,true)],
    ['request/header',request(model,false)],
    ['model/selection',{...model,model:'next'}],
    ['request/header',request({provider:'local',model:'next'},false)],
    ['user/message',{source:{kind:'user'},content:[]}],
    ['session/title',{title:'최종\ud800'}],
  ];
  const events = actions.map(([type,data],seq)=>({
    type, data:type==='user/message'?{...data,id:'msg-'+seq,role:'user'}:data, seq, time:seq===11 ? 1 : 400+seq, ...(type==='user/message'?{surfaceOp:'append'}:{})
  }));
  const inputs = Array.from({length:events.length+1},(_,n)=>({events:events.slice(0,n),preset:'initial'}));
  inputs.push({events:[]}, {events,disabled:'@deepseek-ai/dsh-agent-preset-registry'},
    {events:[{type:'session/title',seq:0,time:0,data:{title:''}}]},
    {events:[{type:'session/title',seq:0,time:0,data:{title:''}}, {type:'session/title',seq:1,time:1,data:{title:'recovered'}}]});
  const expected = inputs.map(input => {
    const relevant = definitions.filter(d => !input.disabled || d.key!=='agentPreset');
    registry.registrations = new Map(relevant.map(def=>[def.key,{refs:1,def}]));
    try {
      const header = input.preset===undefined?{}:{agentPreset:input.preset};
      const restored = registry.restore({},input.events,0,header,0).snapshot;
      return {ok:true, value:JSON.parse(JSON.stringify(restored))};
    } catch { return {ok:false}; }
  });
  const results = runNative(inputs);
  assert.deepEqual(results.plain,expected);
  assert.deepEqual(results.zstd,expected);
  return inputs.length*2;
}

