import assert from 'node:assert/strict';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';

export async function compareHostFaces(rows,run) {
  const wanted=[];
  for (const row of rows) {
    const js=ts.transpileModule(referenceBytes(row).toString('utf8'),{
      compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}
    }).outputText;
    const ns=await import('data:text/javascript;base64,'+Buffer.from(js).toString('base64'));
    const names=Object.keys(ns);
    if (!names.length) { wanted.push([]); continue; }
    assert.deepEqual(names,['apply'],row.path);
    assert.equal(typeof ns.apply,'function',row.path);
    assert.equal(ns.apply.length,0,row.path);
    assert.equal(ns.apply(),undefined,row.path);
    wanted.push(names);
  }
  const ids=rows.map(row=>row.specifier);
  assert.ok(!ids.includes('@fixture/unknown-host-face'));
  assert.deepEqual(run([...ids,'@fixture/unknown-host-face']),[...wanted,null]);
  return {entries:rows.length,plugins:wanted.filter(names=>names.length).length};
}
