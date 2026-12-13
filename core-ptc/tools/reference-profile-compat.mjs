import assert from 'node:assert/strict';
import { runInNewContext } from 'node:vm';
import semver from 'semver';
import { evaluateDeclarations } from './reference-declarations.mjs';

export function compareProfileCompatibility(adapted, runNative) {
  const context = {semver};
  evaluateDeclarations(adapted, {
    'packages/boot/app-boot/src/plugin-compatibility.ts':['objectOf','runtimeVersionOf','identityField','satisfies','unmetRequirements','evaluatePluginCompatibility','pluginCompatibilityWarning'],
  },context);
  const reference = runInNewContext(`({manifest,exemptions,runtime}) => {
    try {
      const issue = evaluatePluginCompatibility(manifest,exemptions,runtime);
      return issue ? {issue,warning:pluginCompatibilityWarning(issue)} : {issue:null};
    } catch (e) { return {error:e.message}; }
  }`,context);
  const cases = [];
  const base = {name:'@example/extension',version:'1.2.0+build'};
  const add = (manifest,runtime='0.2.3-alpha.3',exemptions={}) => cases.push({manifest,runtime,exemptions});
  const versions = ['0.0.0-0','0.0.0-a','0.2.3-alpha.3','1.0.0-alpha','1.2.0-alpha','1.2.3-beta.9','1.2.3','1.3.0-alpha','2.0.0-rc','2.0.0+build',' v1.2.3 ','1.0.0-9007199254740992.x'];
  const ranges = ['',' ','*','>=0.0.0-0','>=0.0.0','1','v1.x','1.x.2','^0.x','^0.0.0','^1.2','^1.2.3','~1.2','~1.2.0','~> 1.2','<= 1.x','<2','>1','>*','<*','>=x','1.2.3-beta.9 - 2','1.2 - 1.2.3','1.0.0 - 1.2.3-beta.9','1 || 2','1 || bad','* || ','1.2.3+build','>=1.0.0 <2','workspace:*','==1','>= 1.2\u00a0< 2','^x.1','~1.x.9','1.0.0-9007199254740993.a','9007199254740991','*\u0085'];
  for (const runtime of versions) for (const dsh of ranges) add({...base,engines:{dsh}},runtime);
  for (const value of [null,[],123,'',{},true]) {
    add(value); add({...base,engines:value}); add({...base,peerDependencies:value});
    add({...base,engines:{dsh:value},peerDependencies:{irrelevant:0}});
    add({...base,engines:{dsh:'*'},peerDependencies:value});
    add({...base,peerDependencies:{'not-related':value}});
  }
  for (const runtime of [' v0.2.3-alpha.3 ','0.2.3-alpha.3','0.2.3-alpha.3+other','00.2.3','v1','v1.2.3',null]) {
    add({...base,engines:{dsh:'>=2'}},runtime,{[base.name+'@'+base.version]:['0.2.3-alpha.3']});
    add({...base,peerDependencies:{'@deepseek-ai/dsh-one':'2','@deepseek-ai/dsh':'workspace:^','@deepseek-ai/dsh-two':'workspace:~','@deepseek-ai/dsh-three':'workspace:*','@deepseek-ai/dshx':'unsupported'}},runtime);
  }
  add({engines:{dsh:'>=20'}}); add({name:' ',version:'1',engines:{dsh:'>=20'}});
  add({name:'p',version:'\ufeff',engines:{dsh:'>=20'}});
  const results = runNative(cases);
  assert.equal(results.length,cases.length);
  cases.forEach((input,i) => assert.deepEqual(results[i],JSON.parse(JSON.stringify(reference(input))),JSON.stringify(input)));
  return {cases:cases.length};
}
