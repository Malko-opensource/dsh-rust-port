import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import ts from 'typescript';
import {nativePathExpressions} from './native-path-expressions.mjs';
import {blob} from './native-host-types.mjs';

export const sha=x=>createHash('sha256').update(x).digest('hex');
export function replayPathStage(stage){
  const read=p=>readFileSync(join(stage,p)),m=JSON.parse(read('manifest.json')),inputs=new Map(),tracked=new Map();
  for(const r of m.cohort){
    const data=read(r.source);assert.equal(blob(data),r.gitBlob,r.path);assert.ok(!inputs.has(r.path));
    inputs.set(r.path,data);tracked.set(r.path,r.gitBlob);
  }
  assert.equal(sha(read('runtime/src/native_path_ops.rs')),m.runtimeHash);
  const p=JSON.parse(read('proof.json'));assert.equal(sha(read('proof.json')),m.proofHash);
  for(const d of p.declarations)assert.equal(tracked.get(d.path),d.sourceBlob);
  if(m.nodePathHashes){
    assert.deepEqual(Object.keys(m.nodePathHashes),['runtime/src/node_path/mod.rs','runtime/src/node_path/generated.rs']);
    for(const [path,hash] of Object.entries(m.nodePathHashes))assert.equal(sha(read(path)),hash);
  }
  const claimedJoins=new Map((p.claimedJoins??[]).map(([path,ranges])=>[path,new Set(ranges)]));
  const rebuilt=nativePathExpressions(inputs,{hostDeclarations:p.declarations,projects:p.projects,occupiedRanges:new Map(p.occupiedRanges),
    joinExpressions:!!m.nodePathHashes,claimedJoins});
  assert.deepEqual(rebuilt.coverage,m.coverage);
  const rows=[...rebuilt.modules].map(([path,{rust,...rest}])=>({path,source:'original/'+path,...rest}));assert.deepEqual(rows,m.rows);
  for(const [target,data]of rebuilt.files)assert.equal(read(target).toString(),data,target);
  return {manifest:m,read};
}
export function independentPathCensus(rows,bytes){
  const counts={sourceSites:0,builtinCalls:0,operands:0,sourceModules:rows.length};
  for(const r of rows){
    const raw=bytes(r.source);assert.equal(blob(raw),r.gitBlob);const f=ts.createSourceFile(r.path,raw.toString(),99,true);
    const nodeAt=new Map();function visit(n){nodeAt.set(n.getStart(f)+':'+n.end,n);ts.forEachChild(n,visit);}visit(f);
    const o={noResolve:true,noLib:true},h=ts.createCompilerHost(o);h.getSourceFile=p=>p===r.path?f:undefined;
    const c=ts.createProgram([r.path],o,h).getTypeChecker();
    for(const v of r.calls){
      const n=nodeAt.get(v.range.join(':'));assert.ok(ts.isCallExpression(n)&&ts.isIdentifier(n.expression)&&n.expression.text===v.alias);
      const d=c.getSymbolAtLocation(n.expression)?.declarations?.[0];assert.ok(d&&ts.isImportSpecifier(d)&&!d.isTypeOnly&&!d.parent.parent.isTypeOnly);
      assert.deepEqual([d.getStart(f),d.end],v.importRange);assert.equal(d.parent.parent.parent.moduleSpecifier.text,v.spec);assert.equal((d.propertyName??d.name).text,v.name);
      assert.ok(r.sites.some(s=>s.range[0]===v.expressionStart&&v.range[0]>=s.range[0]&&v.range[1]<=s.range[1]));counts.builtinCalls++;
    }
    for(const s of r.sites){
      assert.ok(nodeAt.has(s.range.join(':')));for(const a of s.operands){const n=nodeAt.get(a.range.join(':'));assert.ok(n&&(ts.isIdentifier(n)||ts.isPropertyAccessExpression(n)));counts.operands++;}counts.sourceSites++;
    }
  }
  return counts;
}
