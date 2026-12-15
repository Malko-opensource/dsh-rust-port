import ts from 'typescript';
import {isDeepStrictEqual} from 'node:util';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {browserDeclarations} from './browser-declarations.mjs';
import {browserProjectionOwners,runtimeResolution} from './browser-projection-owners.mjs';
import {browserProjectionFacades,existingProjectionForwards,nativeOnlyBrowserSources,projectionFacadeCandidates} from './browser-projection-facades.mjs';
import {clientValueSource} from './client-values.mjs';
import {moduleSpecifier} from './client-modules.mjs';
import {retainedBrowserValues} from './retained-browser-values.mjs';
import {gatewayResolver,gatewayTypeConfig,generatedTypePath} from './gateway-declarations.mjs';
import {referenceBytes} from './reference-values.mjs';
import {clientResolver} from './client-modules.mjs';
import {posix} from 'node:path';

// The ordinary ESM linker establishes the graph used to replace old named
// projections. The project-checked pass runs later and can import either that
// graph or a pre-existing TS/JS owner. Reconcile both records of that later
// pass before replaying the earlier one. Its full links are independently
// reconstructed by verifyProjectCheckedHelpers.
export function projectionLinkStage(manifest) {
  const helpers=new Set(manifest.projectCheckedHelpers.map(row=>row.path));
  if(helpers.size!==manifest.projectCheckedHelpers.length)throw Error('Duplicate project-checked browser helper');
  const pending=new Set(helpers),linked=[];
  for(const row of manifest.browserValues){
    if(helpers.has(row.path)){
      if(row.runtimeLinks?.projectChecked!==true||!pending.delete(row.path))throw Error('Project-checked browser stage differs: '+row.path);
    }else if(row.runtimeLinks){
      if(row.runtimeLinks.projectChecked||row.runtimeLinks.dependencies.some(path=>helpers.has(path))||
         row.runtimeLinks.bindings.some(binding=>helpers.has(binding.path)))throw Error('Premature project-checked browser dependency: '+row.path);
      linked.push(row);
    }
  }
  if(pending.size)throw Error('Missing project-checked browser helper: '+[...pending][0]);
  return linked;
}

// Recreate old projection bytes from the original source for facades that
// have been replaced by live reexports. All other proofs read published bytes.
export function checkProjectionOutputs(root,m,libraries) {
  const sources=new Map(m.projectionProofInputs.map(r=>[r.path,referenceBytes(r)]));
  const generated=new Map(),promoted=new Set([...m.projectionFacades,...m.existingBrowserForwards].map(r=>r.path));
  const owners=new Map([...m.remoteGraph.owners.map(r=>[generatedTypePath(r),r.target]),...m.slotTypes.map(r=>[r.path,r.js]),...m.adapted.filter(r=>r.browserModule).map(r=>[r.path,r.browserModule.target]),
    ...m.client.map(r=>[r.path,r.target]),...m.browserValues.filter(r=>!r.runtimeLinks).map(r=>[r.path,r.target])]);
  const retained=retainedBrowserValues(m.adapted,referenceBytes,t=>readFileSync(join(root,t)),libraries).filter(r=>!owners.has(r.path));
  if(!isDeepStrictEqual(retained,m.retainedValueOwners))throw Error('Original JS differs from the retained browser module');
  for(const r of retained)owners.set(r.path,r.target);
  for(const r of m.adapted.filter(r=>r.projection)){
    const raw=referenceBytes(r);
    sources.set(r.path,raw);
    const p=r.projection,target=p.target;
    if(r.browserModule)generated.set(r.browserModule.target,readFileSync(join(root,r.browserModule.target)));
    if(promoted.has(r.path)) {
      const tree=ts.createSourceFile(r.path,raw.toString(),ts.ScriptTarget.Latest,true);
      generated.set(target,browserDeclarations(tree,p));
    } else generated.set(target,readFileSync(join(root,target)));
  }
  const gateway=m.gatewayTypeGraph;
  const cfg=gatewayTypeConfig(referenceBytes(gateway.tsconfig),m.remoteGraph.owners,gateway.manifests.map(r=>[r.path,referenceBytes(r)]));
  const locate=gatewayResolver(sources,cfg.paths,cfg.exports);
  const packages=new Map();
  for (const [path,raw] of sources) if (path.endsWith('/package.json')) {
    const pkg=JSON.parse(raw);
    packages.set(pkg.name,{root:posix.dirname(path),exports:pkg.exports});
  }
  const resolveSource=clientResolver(sources,packages,cfg.paths);
  const tracked=new Map(JSON.parse(readFileSync(join(root,'inventory/all-files.json'),'utf8')).files.map(r=>[r.path,r]));
  const inputs={sources,adapted:m.adapted,generated,owners,packages,tracked,paths:cfg.paths,
    resolve:(spec,from)=>resolveSource(spec,from)??locate(spec,from)};
  const forwards=existingProjectionForwards(inputs);
  if(!isDeepStrictEqual([...forwards.values()].map(({js,...row})=>row),m.existingBrowserForwards))throw Error('Browser function forwards differ');
  for(const {target,js} of forwards.values())if(readFileSync(join(root,target),'utf8')!==js)throw Error('Browser projection identity differs: '+target);
  const projections=browserProjectionOwners(inputs),candidates=projectionFacadeCandidates({...inputs,forwards});
  const shared=nativeOnlyBrowserSources(m.adapted);
  const linked=projectionLinkStage(m);
  const sharedTarget=new Map(linked.filter(r=>shared.has(r.path)).map(r=>[r.target,r.path]));
  const runtime=runtimeResolution(sources,inputs.resolve,inputs),seen=new Set();
  for(const r of linked){
    const links=Object.entries(r.links).filter(([,to])=>sharedTarget.has(posix.join(posix.dirname(r.target),to)));
    if(!links.length)continue;
    const file=ts.createSourceFile(r.target,clientValueSource(referenceBytes(r).toString()),ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
    const names=new Set();
    function visit(n){const s=moduleSpecifier(n);if(s&&ts.isStringLiteralLike(s))names.add(s.text);ts.forEachChild(n,visit);}
    visit(file);
    for(const [spec,to] of links){
      const dest=sharedTarget.get(posix.join(posix.dirname(r.target),to));
      if(!names.has(spec)||runtime(spec,r.path)!==dest)throw Error('Original browser import of native source differs: '+r.path+' '+spec);
      seen.add(dest);
    }
  }
  if(seen.size!==sharedTarget.size)throw Error('Missing original web consumer of a native source');
  const values=linked.map(r=>({...r,...r.runtimeLinks,js:readFileSync(join(root,r.target),'utf8')}));
  const actual=browserProjectionFacades({candidates,values});
  if(actual.size!==m.projectionFacades.length)throw Error('Browser projection facade count differs');
  for(const r of m.projectionFacades){
    const facade=actual.get(r.path);
    if(!facade || r.ownerTarget!==facade.ownerTarget || r.target!==facade.target || !isDeepStrictEqual(r.names,[...facade.names]) ||
        readFileSync(join(root,r.target),'utf8')!==facade.js) throw Error('Browser projection facade differs: '+r.path);
  }
  return projections;
}
