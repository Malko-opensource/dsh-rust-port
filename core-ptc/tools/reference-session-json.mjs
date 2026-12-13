import assert from 'node:assert/strict';
import {createContext, runInContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {sessionJsonPath} from './session-format-json.mjs';

export function compareSessionJson(translated, run) {
  const context = createContext({AbortSignal});
  const calls = {
    count:'sessionFormatCount', signed:'sessionFormatSafeInteger', version:'sessionFormatVersion',
    inspect:'inspectSessionFormatVersion', object:'isSessionFormatJsonObject',
    snapshot:'snapshotSessionFormatJson', header:'snapshotSessionFormatHeader',
    equal:'deepEqualJson', valid:'isJsonValue',
  };
  evaluateDeclarations([...translated.adapted, ...translated.errorModules], {
    'packages/util/values/src/index.ts': [
      'hasIntrinsicConstructor','isIntrinsicObjectPrototype','hasPlainArrayPrototype','hasPlainObjectPrototype',
      'enumerableStringKeys','walkJsonValue','snapshotJsonValue','isJsonValue','deepEqualJson','deepFreeze',
    ],
    'packages/session/session-format/src/error.ts':['SessionFormatError'],
    [sessionJsonPath]:Object.values(calls).filter(key => !['deepEqualJson','isJsonValue'].includes(key)),
  }, context);
  const parse = runInContext('JSON.parse',context);
  const cases = [];
  for (const raw of ['-0','0','-1','1.5','1e400','-1e400','9007199254740991','9007199254740992',
    'null','[]','{}','true','"0"']) {
    for (const op of ['count','signed','version','object','valid','snapshot'])
      cases.push({op,raw,...(['count','signed'].includes(op) ? {label:'n\ud800'} : {})});
  }
  const header = {version:4,id:'a\udfff',createdAt:0,isSeeded:false,delegationDepth:0,extra:['😀',{'01':'z'}]};
  cases.push({op:'header',raw:JSON.stringify(header)},{op:'header',raw:'[]',label:''});
  for (const key of Object.keys(header).slice(0,5)) {
    const candidate = {...header};
    delete candidate[key];
    cases.push({op:'header',raw:JSON.stringify(candidate),label:'H\ud800'});
    cases.push({op:'header',raw:JSON.stringify({...header,[key]:null})});
  }
  for (const raw of ['null','[]','{}','{"version":2.0,"ignored":-0}','{"version":-0}','{"version":"2"}'])
    cases.push({op:'inspect',raw});
  for (const raw of ['{"bad":-0,"bad":0}','{"bad":0,"bad":-0}',
    '{"b":1,"10":2,"2":3,"b":3,"__proto__":{"constructor":5},"\\ud800":"\\udfff"}',
    '['.repeat(1600)+'null'+']'.repeat(1600), '[{"n":1e400}]']) {
    cases.push({op:'snapshot',raw},{op:'valid',raw});
  }
  cases.push({op:'header',raw:'{"id":1,"extra":-0}'},{op:'header',raw:'{"id":1}'});
  for (const [raw,other] of [
    ['{"__proto__":{}}','{"x":1}'],['{"x":1}','{"__proto__":{}}'],['{"__proto__":[]}','{"x":1}'],
    ['{"toString":{}}','{"x":1}'],['{"z":[1,{"a":0}],"w":1}','{"w":1,"z":[1,{"a":-0}]}'],
    ['[1,2]','[2,1]'],['1e400','2e400'], ['"\\udfff"','"\\ud800"'],
  ]) cases.push({op:'equal',raw,other});
  const expected = cases.map(({op,raw,other,label}) => {
    const fn = runInContext(calls[op],context);
    const value = parse(raw);
    try {
      const result = fn(value, op==='equal' ? parse(other) : label);
      if (op==='snapshot' || op==='header') return {kind:'document',value:JSON.stringify(result)};
      return {kind:typeof result==='number'?'number':'boolean',value:result};
    } catch (error) {
      if (error.name!=='SessionFormatError') throw error;
      return {kind:'error',value:{name:error.name,message:error.message}};
    }
  });
  const actual = run(cases);
  assert.equal(actual.length,cases.length);
  for (const [i,result] of actual.entries()) {
    if (result.kind==='document') result.value=JSON.stringify(JSON.parse(result.value));
    assert.deepEqual(result,expected[i],cases[i].op+' #'+i);
  }
  return {cases:cases.length,operations:Object.keys(calls).length};
}
