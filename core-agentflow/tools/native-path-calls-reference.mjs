import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,posix,win32} from 'node:path';
import ts from 'typescript';
import {nativePathCalls,nativePathInput,nativePathTarget} from './native-path-calls.mjs';
import {referenceBytes} from './reference-values.mjs';

export function verifyNativePathCalls(root,manifest,declarations,inventory){
  const sources=new Map();
  for(const decl of declarations.filter(r=>nativePathInput(r.path))){
    const path=decl.path,gitBlob=inventory.get(path)?.blob;
    assert.equal(gitBlob,decl.sourceBlob,path);
    sources.set(path,referenceBytes({path,gitBlob,source:'upstream/native-path/'+path}));
  }
  const rebuilt=nativePathCalls(sources,declarations);
  assert.deepEqual(manifest.nativePathRows,rebuilt.rows);
  assert.deepEqual(manifest.nativePathInputs,rebuilt.inputs);
  assert.deepEqual(manifest.nativePathMounts,rebuilt.mounted);
  assert.deepEqual(manifest.nativePathCoverage,rebuilt.coverage);
  assert.equal(readFileSync(join(root,nativePathTarget),'utf8'),rebuilt.code);
  return rebuilt.coverage;
}

const units=s=>Array.from({length:s.length},(_,i)=>s.charCodeAt(i));
export function pathCallCases(rows,read){
  const cases=[],expected=[];
  function add(key,windows,values,originalArgs){
    cases.push({key,windows,args:values.map(units)});
    expected.push(units((windows?win32:posix).join(...originalArgs)));
  }
  const samples=[[],[''],['.',''],['..','..',''],['//','a','b/'],['//server','share','..','x/'],
    ['C:','a/../b'],['C:/','..',''],['\\\\?\\C:\\','a/..'],['NUL:','..'],['CONx'],['a','..','q:r'],
    ['한글','e\u0301','\ud800','\udc00'],['a\u0000b','../q/'],['//?/UNC','server','share','../x']];
  for(const args of samples)for(const windows of [false,true])add(null,windows,args,args);
  for(const row of rows){
    const raw=read(row.path).toString(),f=ts.createSourceFile(row.path,raw,ts.ScriptTarget.Latest,true);
    const calls=new Map(),constants=new Map();
    for(const s of f.statements)if(ts.isVariableStatement(s)&&s.declarationList.flags&ts.NodeFlags.Const){
      for(const d of s.declarationList.declarations)if(ts.isIdentifier(d.name)&&d.initializer&&ts.isStringLiteralLike(d.initializer))constants.set(d.name.text,d);
    }
    function visit(n){if(ts.isCallExpression(n))calls.set(n.getStart(),n);ts.forEachChild(n,visit);}
    visit(f);
    for(const site of row.sites){
      const node=calls.get(site.range[0]);
      assert.equal(node?.end,site.range[1]);
      for(const seed of samples.filter(a=>a.length)){
        const inputs=site.params.map((_,i)=>seed[i%seed.length]);
        const args=node.arguments.map(arg=>{
          if(ts.isStringLiteralLike(arg))return arg.text;
          const index=site.params.findIndex(p=>p.range[0]===arg.getStart()&&p.range[1]===arg.end&&p.expression===arg.getText());
          if(index>=0)return inputs[index];
          assert(ts.isIdentifier(arg),arg.getText());
          const decl=constants.get(arg.text);
          assert(decl?.end<node.getStart(),arg.getText());
          return decl.initializer.text;
        });
        for(const windows of [false,true])add(row.path+'#'+site.name,windows,inputs,args);
      }
    }
  }
  return {cases,expected};
}
