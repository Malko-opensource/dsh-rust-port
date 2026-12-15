import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {gzipSync,gunzipSync} from 'node:zlib';
import ts from 'typescript';
import {sourceProjects} from './original-projects.mjs';
import {referenceBytes} from './reference-values.mjs';

const target='upstream/host-project-declarations/types.json.gz';
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');

// Host and browser projects can augment the same module with different types.
// Keep the original host ABI in its own namespace, including the source and
// project hashes for each declaration that a native lowering can consume.
export function hostProjectInputs(result,solution){
  const direct=sourceProjects(solution,'host').map(path=>path.endsWith('.json')?path:path+'/tsconfig.json');
  const configs=new Set(result.projects.map(r=>r.path));
  const declarations=result.declarations.map(({externalScopes,...row})=>row);
  const bytes=gzipSync(JSON.stringify({projects:result.projects,declarations}));
  return {bytes,target,record:{target,hash:digest(bytes),inputs:result.inputs,direct:direct.length,
    unresolved:direct.filter(path=>!configs.has(path)),successfulProjects:configs.size,emittedSources:declarations.length,
    failed:result.failed,conflicts:result.conflicts,providers:result.providers}};
}

export function referenceHostProjects(root,manifest,tracked){
  const row=manifest.hostProjectBuild;
  const solution=referenceBytes(row.solution);
  if(row.solution.path!=='tsconfig.host.json'||row.solution.gitBlob!==tracked.get(row.solution.path)?.blob||row.inputs.references!==row.solution.gitBlob||
    row.inputs.revision!==manifest.revision||row.inputs.typescript!==ts.version||
    !['manager','lock','remotes'].every(k=>isDeepStrictEqual(row.inputs[k],manifest.originalProjectBuild.inputs[k])))throw Error('Unexpected host compiler inputs');
  const bytes=readFileSync(join(root,target));
  if(row.target!==target||row.hash!==digest(bytes))throw Error('Original host compiler artifact differs');
  const data=JSON.parse(gunzipSync(bytes));
  const projects=new Map(data.projects.map(p=>[p.path,p.gitBlob]));
  if(projects.size!==data.projects.length||projects.size!==row.successfulProjects||data.declarations.length!==row.emittedSources)throw Error('Original host compiler totals differ');
  const required=sourceProjects(solution,'host').map(p=>p.endsWith('.json')?p:p+'/tsconfig.json');
  if(row.direct!==required.length||!isDeepStrictEqual(required.filter(p=>!projects.has(p)),row.unresolved))throw Error('Original host project closure differs');
  for(const [path,blob] of projects)if(tracked.get(path)?.blob!==blob)throw Error('Unverified host project: '+path);
  const paths=new Set();
  for(const r of data.declarations){
    if(paths.has(r.path)||projects.get(r.project)!==r.configBlob||tracked.get(r.path)?.blob!==r.sourceBlob)throw Error('Host declaration source differs: '+r.path);
    paths.add(r.path);
  }
  return data;
}
