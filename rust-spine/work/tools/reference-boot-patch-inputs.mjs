import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {runInNewContext} from 'node:vm';
import {profileBootReference} from './reference-config-dump.mjs';

export function bootPatchInputsCases(manifest,dir){
  fs.mkdirSync(dir,{recursive:true});
  const {context}=profileBootReference(manifest.adapted);
  const api=runInNewContext('({loadOptionalPatches,loadOverlayPatches})',context);
  const cases=[],expected=[],labels=[];
  function add(label,filename,optional){
    const item={bin:'fixture-app',file:filename,optional};
    cases.push(item);labels.push(label);
    try{
      const rows=(optional?api.loadOptionalPatches:api.loadOverlayPatches)(item.bin,item.file);
      expected.push(rows===undefined?{}:JSON.parse(JSON.stringify({rows})));
    }catch(e){expected.push({error:{name:e.name,message:e.message}});}
  }
  const samples={
    empty:'',
    emptyList:'[]',
    badTop:'{}',
    notMapping:'- {}\n- [1]',
    badBeforeAnchor:'- insert: [null]\n- false',
    nullEntry:'- insert: [null]',
    scalarArray:'- insert: [three, true, 1, []]',
    nonArray:'- insert: {forEach: null}',
    nullInsert:'- insert: null',
    unchecked:'- {id: t, name: ./assertion.yml, group: true, config: [{name: ../unchanged}]}',
    nested:'- insert:\n  - name: "./space #?%[caret]^|~.mjs"\n  - group: 1\n    config: [{name: "../child/file.js"}]\n  - group: 0\n    config: [{name: "./unchanged.js"}]\n  - name: "@example/provider"\n  - name: "file:///keep-me"\n',
    expr:'- insert: [{name: !!js local, config: {value: !!js another}}]',
    shared:'- &mapped {name: ./same.js}\n- insert: [*mapped, *mapped]\n- copy: *mapped',
    scalarIdentity:'- literal: &scalar ./same.js\n- insert: [{name: *scalar}]\n- after: *scalar',
    groupAlias:'- root: &child {name: ../nested.mjs}\n- config: &list [*child]\n- groupCopy: &group {group: true, config: *list}\n- insert: [*group]\n- copies: [*child,*group,*list]',
    literalNames:'- insert: [{name: .}, {name: ..}, {name: ".\\\\local"}, {name: a/b}, {name: ""}]',
  };
  if(process.platform==='win32')samples.windows=JSON.stringify([{insert:[
    {name:'c:\\case\\file.js'},{name:'\\\\EXAMPLE\\share\\a#b.mjs'},{name:'\\rooted\\f.mjs'},
  ]}]);
  for(const [label,content] of Object.entries(samples)){
    const file=path.join(dir,label+'.yml');fs.writeFileSync(file,content);
    for(const optional of [true,false])add(label,file,optional);
  }
  fs.mkdirSync(path.join(dir,'not-a-file'),{recursive:true});
  for(const optional of [true,false]){
    add('missing',path.join(dir,'does-not-exist.yml'),optional);
    add('directory',path.join(dir,'not-a-file'),optional);
  }
  return {cases,expected,labels};
}
export function compareBootPatchInputs(manifest,dir,run){
  const {cases,expected,labels}=bootPatchInputsCases(manifest,path.join(dir,'boot-patch-inputs')),actual=run(cases);
  assert.equal(actual.length,expected.length);
  actual.forEach((o,i)=>assert.deepEqual(o,expected[i],labels[i]+' '+cases[i].file));
  return {cases:cases.length,successful:expected.filter(e=>!e.error).length};
}
