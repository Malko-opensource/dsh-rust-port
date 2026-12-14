import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import ts from 'typescript';
import {units} from './language.mjs';
import {blob} from './native-host-types.mjs';
import {nativePathOccupiedRanges} from './native-path-expressions.mjs';
import {primitiveTemplateSites} from './primitive-templates.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
const json=p=>JSON.parse(readFileSync(p));
function prove(path,raw,result) {
  const source=ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
  const nodes=new Map();
  function visit(n) {
    if (ts.isTaggedTemplateExpression(n)) return;
    if (ts.isTemplateExpression(n)) nodes.set(n.getStart(),n);
    ts.forEachChild(n,visit);
  }
  visit(source);
  for (const site of result.sites) {
    const n=nodes.get(site.range[0]);
    assert.ok(n&&n.end===site.range[1],path);
    assert.deepEqual(site.head,units(n.head.text),path);
    assert.equal(site.slots.length,n.templateSpans.length,path);
    let operands=0;
    for(const [idx,s] of site.slots.entries()){
      const span=n.templateSpans[idx];
      assert.deepEqual(s.tail,units(span.literal.text),path);
      assert.deepEqual(s.range,[span.expression.getStart(),span.expression.end],path);
      if(s.kinds)operands++;
    }
    const pos=result.code.indexOf('pub fn '+site.id+'<E>(');
    assert.ok(pos>=0,path);
    const end=result.code.indexOf('\n}',pos);
    assert.deepEqual([...result.code.slice(pos,end).matchAll(/= read_(\d+)\(\)\?;/g)].map(m=>+m[1]),
      Array.from({length:operands},(_,i)=>i),path);
  }
}

export function checkTemplates(reference,baseline,target){
  const rows=json(baseline).files.filter(r=>!r.outputs.length&&['runtime','shell'].includes(r.track)&&r.path.endsWith('.ts')&&!r.path.endsWith('.d.ts'));
  const sources=new Map(rows.map(r=>{
    const value=readFileSync(join(reference,r.path));assert.equal(blob(value),r.gitBlob,r.path);return [r.path,value];
  }));
  const manifest=json(join(root,'upstream/translated.json'));
  const published=nativePathOccupiedRanges(sources,manifest);
  const priorStatus=new Map(json(join(root,'inventory/all-files.json')).files.map(r=>[r.path,r.status]));
  const stats={inputs:rows.length,files:0,sites:0,wholeBodies:0,wholeModules:0,knownIntervalOverlap:0,
    afterKnownIntervals:0,filesAfterKnownIntervals:0,wholeBodiesAfterKnownIntervals:0,onPreviouslyCompleteFiles:0,incompleteFilesAfterKnownIntervals:0,readOnlyBindings:0,memberReads:0,nonTextReads:0};
  const temp=mkdtempSync(join(tmpdir(),'template-metadata-'));
  try {
    const modules=[];
    for(const [p,raw] of sources) {
      const result=primitiveTemplateSites(p,raw);
      if(!result)continue;
      prove(p,raw,result);
      const file='file_'+stats.files;
      writeFileSync(join(temp,file+'.rs'),result.code);
      modules.push('mod '+file+';');
      stats.files++;stats.sites+=result.sites.length;
      stats.wholeBodies+=result.sites.filter(s=>s.function).length;
      const previous=published.get(p)??[];
      for(const row of manifest.pathExpressionRows??[])if(row.path===p)previous.push(...row.sites.map(s=>s.range));
      const ownedFunctions=manifest.multiInputModules?.find(r=>r.path===p)?.functions.map(f=>f.name)??[];
      const net=(previous.length||ownedFunctions.length)?primitiveTemplateSites(p,raw,{occupied:previous,ownedFunctions}):result;
      const kept=net?.sites??[];
      stats.knownIntervalOverlap+=result.sites.length-kept.length;
      stats.afterKnownIntervals+=kept.length;
      stats.filesAfterKnownIntervals+=Number(kept.length>0);
      stats.wholeBodiesAfterKnownIntervals+=kept.filter(s=>s.function).length;
      if(!['queued','requires-rule','adapted-scope'].includes(priorStatus.get(p)))stats.onPreviouslyCompleteFiles+=kept.length;
      else stats.incompleteFilesAfterKnownIntervals+=Number(kept.length>0);
      for(const s of kept)for(const r of s.slots){
        if(r.read==='binding')stats.readOnlyBindings++;
        if(r.read==='member')stats.memberReads++;
        if(r.kinds?.some(k=>k!=='text'))stats.nonTextReads++;
      }
    }
    if(target){
      for(const helper of ['scalar_ops','js_text']) {
        writeFileSync(join(temp,helper+'.rs'),readFileSync(join(root,'runtime/src',helper+'.rs')));
      }
      writeFileSync(join(temp,'lib.rs'),'#![allow(dead_code,unused_imports)]\nmod js_text;\nmod scalar_ops;\n'+modules.join('\n'));
      writeFileSync(join(temp,'Cargo.toml'),'[package]\nname="template-metadata"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="lib.rs"\n[dependencies]\nserde_json={version="1",features=["raw_value","float_roundtrip","preserve_order"]}\n');
      execFileSync('cargo',['check','--offline','--target',target,'--manifest-path',join(temp,'Cargo.toml')],{stdio:'inherit'});
    }
    return stats;
  } finally { rmSync(temp,{recursive:true,force:true}); }
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
  const [ref,baseline,target]=process.argv.slice(2);
  if(!ref||!baseline)throw Error('usage: node tools/check-primitive-templates.mjs <fixed checkout> <baseline sources.json> [Rust metadata target]');
  console.log(JSON.stringify(checkTemplates(ref,baseline,target),null,2));
}
