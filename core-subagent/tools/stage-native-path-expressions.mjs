import {existsSync,mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {dirname,join,resolve,relative,isAbsolute} from 'node:path';
import {fileURLToPath} from 'node:url';
import {root} from './convert.mjs';
import {pendingRules} from './port-gaps.mjs';
import {referenceHostProjects} from './host-project-inputs.mjs';
import {nativePathExpressions,nativePathOccupiedRanges,nativePathClaimedJoins} from './native-path-expressions.mjs';
import {blob} from './native-host-types.mjs';
import {replayPathStage,independentPathCensus,sha} from './native-path-expressions-proof.mjs';

export function stagePathExpressions(sourceRoot,dest){
  if(relative(root,dest)===''||(!relative(root,dest).startsWith('..')&&!isAbsolute(relative(root,dest))))throw Error('Choose an isolated staging folder outside the product tree');
  const inputs=new Map(),inventory=JSON.parse(readFileSync(join(root,'inventory/all-files.json'))),tracked=new Map(inventory.files.map(r=>[r.path,r]));
  const manifest=JSON.parse(readFileSync(join(root,'upstream/translated.json'))),projects=referenceHostProjects(root,manifest,tracked);
  const gaps=pendingRules({includeFiles:true}),paths=gaps.groups.find(r=>r.key==='runtime / requires-rule / unsupported module statement ImportDeclaration (runtime value import)')?.paths??[];
  if(!paths.length||gaps.revision!==manifest.revision)throw Error('Missing pinned runtime import cohort');
  const cohort=paths.map(path=>{const row=tracked.get(path),bytes=readFileSync(join(sourceRoot,path));if(blob(bytes)!==row.blob)throw Error('Pinned source mismatch '+path);
    inputs.set(path,bytes);return {path,source:'original/'+path,gitBlob:row.blob};});
  const prior=nativePathOccupiedRanges(inputs,manifest),declarations=projects.declarations.filter(d=>inputs.has(d.path)),used=new Set(declarations.map(r=>r.project));
  const claimedJoins=nativePathClaimedJoins(inputs,manifest);
  const proof={declarations,projects:projects.projects.filter(r=>used.has(r.path)),occupiedRanges:[...prior].filter(([,ranges])=>ranges.length),
    claimedJoins:[...claimedJoins].map(([path,ranges])=>[path,[...ranges]])};
  const result=nativePathExpressions(inputs,{hostDeclarations:declarations,projects:proof.projects,occupiedRanges:prior,claimedJoins});
  const rows=[...result.modules].map(([path,{rust,...rest}])=>({path,source:'original/'+path,...rest}));
  const support=readFileSync(join(root,'runtime/src/native_path_ops.rs')),proofText=JSON.stringify(proof);
  const joinFiles=new Map([
    ['runtime/src/node_path/mod.rs',readFileSync(join(root,'runtime/src/node_path.rs'))],
    ['runtime/src/node_path/generated.rs',readFileSync(join(root,'runtime/src/node_path/generated.rs'))]
  ]);
  const snapshot={revision:manifest.revision,hostCompiler:manifest.hostProjectBuild.hash,cohort,rows,coverage:result.coverage,proofHash:sha(proofText),runtimeHash:sha(support),
    nodePathHashes:Object.fromEntries([...joinFiles].map(([path,bytes])=>[path,sha(bytes)]))};
  mkdirSync(dirname(dest),{recursive:true});mkdirSync(dest); // exclusive: existing batches are immutable
  function put(p,data){const path=join(dest,p);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,data,{flag:'wx'});}
  try{
    for(const r of cohort)put(r.source,inputs.get(r.path));
    for(const [p,v]of result.files)put(p,v);
    for(const [path,data] of joinFiles)put(path,data);
    put('runtime/src/native_path_ops.rs',support);put('proof.json',proofText);put('manifest.json',JSON.stringify(snapshot));
    const {read}=replayPathStage(dest);return {coverage:result.coverage,original:independentPathCensus(rows,read)};
  }catch(e){rmSync(dest,{recursive:true,force:true});throw e;}
}
if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  const [cmd,a,b]=process.argv.slice(2);
  if(cmd==='generate'&&a&&b)console.log(JSON.stringify(stagePathExpressions(resolve(a),resolve(b)),null,2));
  else if(cmd==='replay'&&a&&!b){const {manifest,read}=replayPathStage(resolve(a));console.log(JSON.stringify({coverage:manifest.coverage,original:independentPathCensus(manifest.rows,read)},null,2));}
  else if(cmd==='compare-windows'&&a&&!b){const {comparePathStage}=await import('./native-path-expressions-parity.mjs');console.log(await comparePathStage(resolve(a)));}
  else throw Error('Use generate <pinned source tree> <new external directory>, replay <directory> or compare-windows <directory>');
}
