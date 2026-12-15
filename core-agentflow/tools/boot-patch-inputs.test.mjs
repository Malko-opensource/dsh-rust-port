import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {runInNewContext} from 'node:vm';
import {pathToFileURL} from 'node:url';
import {bootPatchInputsSource,bootPatchInputsTarget,bootPatchInputsContract} from './boot-patch-inputs.mjs';
import {bootPatchInputsCases} from './reference-boot-patch-inputs.mjs';
import {profileBootReference} from './reference-config-dump.mjs';
import {referenceBytes} from './reference-values.mjs';
const root=new URL('../',import.meta.url);
const manifest=JSON.parse(fs.readFileSync(new URL('upstream/translated.json',root)));
const source=referenceBytes(manifest.adapted.find(r=>r.path===bootPatchInputsSource)).toString();
const emit=s=>bootPatchInputsContract(new Map([[bootPatchInputsSource,s]]));
test('boot patch input contracts preserve guard order, optionality and their filesystem owner',()=>{
  assert.equal(emit(source),fs.readFileSync(new URL(bootPatchInputsTarget,root),'utf8'));
  for(const text of ["entry.name.startsWith('../')","patch.insert?.forEach(visit)","if (!Array.isArray(parsed))","code === 'ENOENT') return undefined"]){
    assert.ok(source.includes(text),text);assert.throws(()=>emit(source.replace(text,text+' && false')),/AST contracts|syntax/);
  }
});
test('original readers preserve shared mapping identity, scalar reassignment and file errors',()=>{
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'boot-patch-'));
  try{
    const {labels,cases,expected}=bootPatchInputsCases(manifest,dir);const at=(l,optional=true)=>expected[labels.findIndex((s,i)=>s===l&&cases[i].optional===optional)];
    const rows=at('shared').rows,url=pathToFileURL(path.join(dir,'same.js')).href;
    assert.equal(rows[0].name,url);assert.equal(rows[2].copy.name,url);
    assert.equal(at('scalarIdentity').rows[0].literal,'./same.js');
    assert.equal(at('groupAlias').rows[4].copies[1].config[0].name,pathToFileURL(path.resolve(dir,'../nested.mjs')).href);
    assert.deepEqual(at('missing'),{});assert.match(at('missing',false).error.message,/ENOENT/);
    assert.equal(at('nonArray').error.name,'TypeError');assert.match(at('badBeforeAnchor').error.message,/entry 2/);
  }finally{fs.rmSync(dir,{recursive:true,force:true});}
});
test('all packaged bundle patch files are independent of a disk module anchor',()=>{
  const index=JSON.parse(fs.readFileSync(new URL('runtime/resources/package-index.json',root)));
  const data=fs.readFileSync(new URL('runtime/resources/package-data.bin',root));
  const {context}=profileBootReference(manifest.adapted);
  const parse=runInNewContext('parsePatchList',context);
  const visited=new Set();let names=0;
  for(const pkg of Object.values(index.packages))for(const file of pkg.patches){
    if(visited.has(file))continue;visited.add(file);
    const [offset,len]=index.files[file],content=data.subarray(offset,offset+len).toString();
    const first=parse('dsh',path.resolve('A',file),content,'overlay'),second=parse('dsh',path.resolve('B',file),content,'overlay');
    assert.deepEqual(first,second,file);
    function visit(row){if(typeof row?.name==='string'){assert.ok(!row.name.startsWith('file:'),file);names++;}if(row?.group&&Array.isArray(row.config))row.config.forEach(visit);}
    for(const patch of first)patch.insert?.forEach(visit);
  }
  assert.equal(visited.size,41);assert.equal(names,377);
});
