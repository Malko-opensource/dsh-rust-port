import assert from 'node:assert/strict';
import {pinnedCommonJs} from './reference-ts.mjs';
import {observationRoot} from './observation-policy.mjs';

const cordis='vendor/cordis/src/index.ts',cosmokit='vendor/cosmokit/src/index.ts';
const brand='packages/util/brand/src/index.ts',fsTypes='packages/fs/fs/src/types.ts';
const packages=new Map([['@deepseek-ai/cosmokit',cosmokit],['@deepseek-ai/dsh-fs',fsTypes],
  ['@deepseek-ai/dsh-llm','packages/util/error/src/index.ts']]);

// Use the pinned Cordis event dispatcher and fiber disposal implementation.
// Type-only vendor edges disappear on TS emit. CommonJS caching preserves cycles.
export function observationOriginal(manifest) {
  const load=pinnedCommonJs(manifest,packages);
  return {Context:load(cordis).Context,policy:load(observationRoot+'index.ts'),
    FsError:load(fsTypes).FsError,brandString:load(brand).brandString};
}

const events={write:'fs/write-intent',edit:'fs/edit-intent',delete:'fs/delete-intent',observed:'fs/observed'};

export function observationScenes() {
  const op=(op,fields={})=>({op,...fields});
  const m=op('mount'),tap=op('tap',{id:1}),d=op('dispose'),t=op('dispose',{id:1});
  const seen=(version,extra={})=>op('observed',{version,...extra});
  const choices=extra=>['write','edit','delete'].map(s=>op(s,extra));
  const out=[
    [m,...choices({}),seen('v1'),...choices({}),seen(null),...choices({}),seen('v2'),...choices({})],
    [...choices({}),seen('bare'),m,...choices({}),seen('v1'),d,...choices({}),m,...choices({})],
    [m,tap,seen('v1'),...choices({}),d,...choices({}),t,...choices({})],
    [tap,m,seen('v1'),...choices({}),t,...choices({})],
    [m,seen('A1'),...choices({actor:'B'}),seen('B1',{actor:'B'}),...choices({}),...choices({actor:'B'}),op('forget'),...choices({}),...choices({actor:'B'})],
    [m,op('mount',{context:1,id:1}),seen('v1'),...choices({context:1}),seen('v2',{context:1}),...choices({}),...choices({context:1}),d,...choices({context:1})],
    [m,seen('v1',{display:'first spelling'}),...choices({display:'alias'}),...choices({key:'other',display:'first spelling'}),seen(null,{key:'other'}),...choices({key:'other',display:'different spelling'})],
    [m,seen(''),...choices({}),seen('\ud800',{key:'\udfff'}),...choices({key:'\udfff',display:'x\ud800'}),...choices({key:'\ud800',display:'x\udfff'})],
    [m,op('edit',{during:{version:'between receipt and decision'}}),op('delete',{during:{version:null}}),op('write',{during:{version:'v3'}})],
  ];
  for(const actor of ['none','noAgent','noSession']) {
    out.push([m,seen('v1',{actor}),...choices({actor}),...choices({}),seen('A1'),...choices({actor}),...choices({})]);
  }
  return out;
}

async function reference(api,scene) {
  const contexts=new Map(), fibers=new Map(), sessions=new Map();
  let hits=0;
  const answers=[];
  for(const a of scene) {
    const context=a.context??0,id=a.id??0,owner=a.actor??'A';
    if(!contexts.has(context))contexts.set(context,new api.Context());
    const ctx=contexts.get(context);
    if(!sessions.has(owner))sessions.set(owner,{});
    const actor=owner==='none'?undefined:owner==='noAgent'?{}:owner==='noSession'?{agent:{}}:{agent:{session:sessions.get(owner)}};
    const target={targetKey:a.key??'key',displayPath:a.display??'file.txt'};
    const observe=version=>ctx.emit(events.observed,target,version==null?{kind:'absent'}:{kind:'present',version},actor);
    let value;
    switch(a.op) {
      case 'mount': fibers.set(id,await ctx.plugin(api.policy));break;
      case 'dispose': await fibers.get(id).dispose();fibers.delete(id);break;
      case 'forget':sessions.delete(owner);break;
      case 'tap': {
        const clean=[];
        for(const [k,name] of Object.entries(events))clean.push(ctx.on(name,()=>{
          hits++;
          if(k!=='observed')return Promise.resolve(k==='write'?{kind:'createIfAbsent'}:{version:'tap'});
        }));
        fibers.set(id,{dispose(){for(const remove of clean)remove();}});break;
      }
      case 'observed':observe(a.version);break;
      default: {
        const pending=ctx.waterfall(events[a.op],target,actor,()=>undefined);
        if(a.during)observe(a.during.version);
        try {value=await pending;} catch(e) {
          if(!(e instanceof api.FsError))throw e;
          answers.push(['error',e.code,e.message,hits]);continue;
        }
      }
    }
    answers.push(['ok',value??null,hits]);
  }
  return answers;
}

export async function compareObservation(manifest, run) {
  const api=observationOriginal(manifest), scenes=observationScenes(),expected=[];
  const registrations=[];
  api.policy.apply({effect(_factory,label){registrations.push(['effect',label]);},on(name){registrations.push(['on',name]);}});
  for(const scene of scenes)expected.push(await reference(api,scene));
  const actual=run(scenes);
  assert.deepStrictEqual(actual.name,api.policy.name);
  assert.deepStrictEqual(actual.registrations,registrations);
  for (const [index,result] of expected.entries())assert.deepStrictEqual(actual.scenes[index],result,'observation scene '+index);
  assert.equal(actual.scenes.length,expected.length);
  return {scenes:scenes.length,actions:scenes.reduce((n,s)=>n+s.length,0)};
}
