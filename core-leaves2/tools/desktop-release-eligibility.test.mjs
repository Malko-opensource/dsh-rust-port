import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
import test from 'node:test';
import semver from 'semver';
import ts from 'typescript';
import {packageIntegrity,releaseEligibilityContract,updaterInput,updaterTarget,verifyUpdaterInput} from './desktop-release-eligibility.mjs';

const read=path=>readFileSync(new URL('../'+path,import.meta.url),'utf8');
test('update eligibility uses the pinned package integrity and regenerates its staging manifest',()=>{
  const code=read(updaterInput),lock='\n  electron-updater@6.8.9:\n    resolution: {integrity: '+packageIntegrity+'}';
  assert.equal(verifyUpdaterInput(code,lock),read(updaterTarget));
  assert.throws(()=>verifyUpdaterInput(code+'\n',lock),/source bytes/);
  assert.throws(()=>releaseEligibilityContract(code.replace('return percentage < stagingPercentage','return percentage <= stagingPercentage')),/staged release/);
});

test('pinned electron-updater methods reproduce minimum release and staging boundary vectors',async()=>{
  const tree=ts.createSourceFile(updaterInput,read(updaterInput),ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const owner=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='AppUpdater');
  const names=['checkIfUpdateSupported','isStagingMatch'];
  const methods=names.map(name=>owner.members.find(node=>ts.isMethodDeclaration(node)&&node.name.getText()===name).getText());
  for(const row of JSON.parse(read('tools/desktop-release-eligibility-cases.json'))){
    const reference=runInNewContext('({' + methods.join(',') + '})',{
      os_1:{release:()=>row.release},semver_1:semver,
      builder_util_runtime_1:{UUID:{parse:value=>Buffer.from(value.replaceAll('-',''),'hex')}},
    });
    const input={minimumSystemVersion:row.minimum,stagingPercentage:row.percentage};
    reference._logger={info(){},warn(){}};
    reference.stagingUserIdPromise={value:Promise.resolve(row.uuid)};
    assert.equal(reference.checkIfUpdateSupported(input)&&await reference.isStagingMatch(input),row.accepted,row.uuid);
  }
});
